//! The thread the tray runs on, its name on the bus, and who comes and goes.

use std::{collections::HashMap, sync::Arc, time::Duration};

use mcsapi_compositor::Remote;
use tokio::{sync::mpsc, task::JoinHandle};
use tracing::{info, warn};
use zbus::{
    Connection,
    connection::Builder,
    export::ordered_stream::OrderedStreamExt,
    fdo::{DBusProxy, RequestNameFlags, RequestNameReply},
    names::BusName,
    object_server::SignalEmitter,
};

use crate::{
    Change, Pick, Report, Trayed,
    item::Item,
    sandbox::Sandbox,
    watcher::{Address, Known, Watcher},
};

/// An item that is being followed.
struct Followed {
    /// Its app's own name on the bus.
    name: String,
    picks: mpsc::UnboundedSender<Option<String>>,
    task: JoinHandle<()>,
}

/// The tray's host.
pub struct Host {
    report: Report,
    known: Known,
    items: HashMap<String, Followed>,
}

impl Host {
    /// How long an app may take to answer. It holds up nobody else's icon.
    const PATIENCE: Duration = Duration::from_secs(10);
    /// How many items one program may have.
    const MOST: usize = 32;

    /// Serves on the session bus until the process exits. Without a bus, or
    /// with another watcher on it, the bar shows no apps' icons.
    pub fn start<S: Trayed>(remote: Remote<S>) {
        let host = Self::new(Arc::new(move |change| {
            remote.run(move |session: &mut S| session.tray_changed(change));
        }));
        let spawned = std::thread::Builder::new()
            .name("tray".into())
            .spawn(move || host.run());
        if let Err(e) = spawned {
            warn!("tray: {e}");
        }
    }

    pub(crate) fn new(report: Report) -> Self {
        Self {
            report,
            known: Known::default(),
            items: HashMap::new(),
        }
    }

    fn run(self) {
        let served = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(zbus::Error::from)
            .and_then(|runtime| runtime.block_on(self.serve(Builder::session())));
        if let Err(e) = served {
            warn!("tray: {e}");
        }
    }

    /// Serves on the bus `builder` connects to, for as long as that lasts.
    pub(crate) async fn serve(mut self, builder: Builder<'static>) -> zbus::Result<()> {
        let (came, mut coming) = mpsc::unbounded_channel();
        let watcher = Watcher::new(self.known.clone(), came);
        let connection = builder
            .method_timeout(Self::PATIENCE)
            .serve_at(Watcher::PATH, watcher)
            .build()
            .await?;
        let bus = DBusProxy::new(&connection).await?;
        // Before the first app can call, so that none leaves unseen.
        let mut owners = bus.receive_name_owner_changed().await?;
        let (picks, mut picked) = mpsc::unbounded_channel();
        (self.report)(Change::Ready(picks));
        match connection
            .request_name_with_flags(Watcher::NAME, RequestNameFlags::DO_NOT_QUEUE)
            .await
        {
            Ok(RequestNameReply::PrimaryOwner | RequestNameReply::AlreadyOwner) => {}
            Ok(_) | Err(zbus::Error::NameTaken) => {
                warn!("another tray owns {}; derisk shows no icons", Watcher::NAME);
                return Ok(());
            }
            Err(e) => return Err(e),
        }
        info!("tray on the session bus");
        let emitter = SignalEmitter::new(&connection, Watcher::PATH)?;
        // Apps that found no tray when they started wait for this.
        Watcher::status_notifier_host_registered(&emitter).await?;
        loop {
            tokio::select! {
                Some(address) = coming.recv() => {
                    // An app that has left since shows nothing.
                    if let Err(error) = self.add(&bus, &emitter, address).await {
                        warn!("tray: {error}");
                    }
                }
                changed = owners.next() => {
                    let Some(changed) = changed else { return Ok(()) };
                    let changed = changed.args()?;
                    if changed.new_owner().is_none() {
                        self.gone(&emitter, changed.name()).await?;
                    }
                }
                Some(Pick { id, entry }) = picked.recv() => {
                    if let Some(item) = self.items.get(&id) {
                        let _ = item.picks.send(entry);
                    }
                }
            }
        }
    }

    /// Follows the item at `address`, which its app registered.
    async fn add(
        &mut self,
        bus: &DBusProxy<'_>,
        emitter: &SignalEmitter<'_>,
        address: Address,
    ) -> zbus::Result<()> {
        let id = address.id();
        let name = BusName::try_from(address.name.as_str())?;
        let name = bus.get_name_owner(name).await?;
        let of_app = self
            .items
            .values()
            .filter(|item| item.name == name.as_str());
        if of_app.count() >= Self::MOST || !self.known.add(id.clone()) {
            return Ok(());
        }
        let connection: &Connection = bus.inner().connection();
        let (picks, picked) = mpsc::unbounded_channel();
        let item = Item {
            bus: connection.clone(),
            id: id.clone(),
            name: name.to_string(),
            path: address.path,
            files: Sandbox::of(bus, &name).await,
            report: Arc::clone(&self.report),
        };
        let followed = Followed {
            name: name.to_string(),
            picks,
            task: tokio::spawn(item.follow(picked)),
        };
        self.items.insert(id.clone(), followed);
        Watcher::status_notifier_item_registered(emitter, &id).await?;
        // It may have left before it was looked up, and then nothing more is
        // heard of it.
        if !bus.name_has_owner(name.clone().into()).await? {
            self.gone(emitter, &name).await?;
        }
        Ok(())
    }

    /// Takes off every item of the app that had `name`.
    async fn gone(&mut self, emitter: &SignalEmitter<'_>, name: &str) -> zbus::Result<()> {
        let of_app = self.items.extract_if(|_, item| item.name == name);
        for (id, item) in of_app.collect::<Vec<_>>() {
            item.task.abort();
            self.known.remove(&id);
            Watcher::status_notifier_item_unregistered(emitter, &id).await?;
            (self.report)(Change::Gone(id));
        }
        Ok(())
    }
}
