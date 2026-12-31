//! Whose menus are where, and who comes and goes.

use std::{collections::BTreeMap, time::Duration};

use mcsapi_compositor::BusMenu;
use tokio::{sync::mpsc, task::JoinHandle};
use tracing::{info, warn};
use zbus::{
    connection::Builder,
    export::ordered_stream::OrderedStreamExt as _,
    fdo::{DBusProxy, RequestNameFlags, RequestNameReply},
};

use crate::{
    Order, Report,
    follow::{Ask, Follower},
    registrar::{Asked, Registered, Registrar},
};

/// Menus that are being followed.
struct Followed {
    menu: BusMenu,
    /// Their app's own name on the bus.
    name: String,
    asks: mpsc::UnboundedSender<Ask>,
    task: JoinHandle<()>,
}

/// A window of the session. Its process and its menus arrive in either order.
#[derive(Default)]
pub(crate) struct Window {
    pub(crate) process: Option<u32>,
    /// Its app ID.
    pub(crate) app: String,
    /// Where its app says its menus are.
    pub(crate) named: Option<BusMenu>,
    followed: Option<Followed>,
}

/// Follows the menus of every window.
pub(crate) struct Server {
    report: Report,
    pub(crate) windows: BTreeMap<u64, Window>,
    pub(crate) registered: Registered,
}

impl Server {
    /// How long an app may take to answer. It holds up nobody else's menus.
    const PATIENCE: Duration = Duration::from_secs(10);

    pub(crate) fn new(report: Report) -> Self {
        Self {
            report,
            windows: BTreeMap::new(),
            registered: Registered::default(),
        }
    }

    /// Serves on the bus `builder` connects to, for as long as that lasts.
    pub(crate) async fn serve(
        mut self,
        builder: Builder<'static>,
        mut orders: mpsc::UnboundedReceiver<Order>,
    ) -> zbus::Result<()> {
        let (asked, mut asking) = mpsc::unbounded_channel();
        let connection = builder
            .method_timeout(Self::PATIENCE)
            .serve_at(Registrar::PATH, Registrar(asked))
            .build()
            .await?;
        let bus = DBusProxy::new(&connection).await?;
        // Before the first app can call, so that none leaves unseen.
        let mut owners = bus.receive_name_owner_changed().await?;
        match connection
            .request_name_with_flags(Registrar::NAME, RequestNameFlags::DO_NOT_QUEUE)
            .await
        {
            Ok(RequestNameReply::PrimaryOwner | RequestNameReply::AlreadyOwner) => {
                info!("app menus on the session bus");
            }
            // Those that name them over Wayland can still be shown.
            Ok(_) | Err(zbus::Error::NameTaken) => {
                warn!("another program owns {}", Registrar::NAME);
            }
            Err(e) => return Err(e),
        }
        loop {
            tokio::select! {
                order = orders.recv() => match order {
                    Some(order) => self.order(&bus, order).await,
                    None => return Ok(()),
                },
                Some(asked) = asking.recv() => self.asked(&bus, asked).await,
                changed = owners.next() => {
                    let Some(changed) = changed else { return Ok(()) };
                    let changed = changed.args()?;
                    if changed.new_owner().is_none() {
                        self.registered.left(changed.name());
                        self.left(changed.name());
                    }
                }
            }
        }
    }

    async fn order(&mut self, bus: &DBusProxy<'_>, order: Order) {
        match order {
            Order::Opened {
                window,
                process,
                app,
            } => {
                let opened = self.windows.entry(window).or_default();
                (opened.process, opened.app) = (Some(process), app);
                self.find(bus, window).await;
            }
            Order::Named { window, menu } => {
                self.windows.entry(window).or_default().named = menu;
                self.find(bus, window).await;
            }
            Order::Closed(window) => {
                if let Some(followed) = self.windows.remove(&window).and_then(|w| w.followed) {
                    followed.task.abort();
                }
            }
            Order::Show {
                window,
                title,
                ready,
            } => self.ask(window, Ask::Show(title, ready)),
            Order::Pick { window, item } => self.ask(window, Ask::Pick(item)),
        }
    }

    fn ask(&self, window: u64, ask: Ask) {
        let window = self.windows.get(&window);
        if let Some(followed) = window.and_then(|window| window.followed.as_ref()) {
            let _ = followed.asks.send(ask);
        }
    }

    /// Takes in what an app asked of the registrar.
    async fn asked(&mut self, bus: &DBusProxy<'_>, asked: Asked) {
        // One that has left since has no menus.
        if let Some(origin) = Self::origin(bus, &asked.name).await {
            self.registered.take(asked, origin);
        }
        let windows: Vec<u64> = self.windows.keys().copied().collect();
        for window in windows {
            self.find(bus, window).await;
        }
    }

    /// Follows the menus of `window` where they are now.
    async fn find(&mut self, bus: &DBusProxy<'_>, window: u64) {
        let place = self.place(bus, window).await;
        let Some(of) = self.windows.get_mut(&window) else {
            return;
        };
        let had = of.followed.as_ref();
        if had.map(|had| (&had.menu, &had.name)) == place.as_ref().map(|(menu, name)| (menu, name))
        {
            return;
        }
        if let Some(had) = of.followed.take() {
            had.task.abort();
            (self.report)(window, Vec::new());
        }
        let Some((menu, name)) = place else { return };
        let (asks, asked) = mpsc::unbounded_channel();
        let follower = Follower {
            bus: bus.inner().connection().clone(),
            window,
            menu: menu.clone(),
            name: name.clone(),
            report: self.report.clone(),
        };
        of.followed = Some(Followed {
            menu,
            name,
            asks,
            task: tokio::spawn(follower.follow(asked)),
        });
    }

    /// Takes off the menus of the app that had `name`.
    fn left(&mut self, name: &str) {
        for (window, of) in &mut self.windows {
            if let Some(had) = of.followed.take_if(|had| had.name == name) {
                had.task.abort();
                (self.report)(*window, Vec::new());
            }
        }
    }
}
