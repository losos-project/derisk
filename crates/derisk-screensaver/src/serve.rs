//! The thread the screen saver runs on, its name on the bus, and what it
//! hears there.

use std::sync::Arc;

use mcsapi_compositor::Remote;
use tokio::sync::watch;
use tracing::warn;
use zbus::{
    connection::Builder,
    export::ordered_stream::OrderedStreamExt,
    fdo::{DBusProxy, RequestNameFlags, RequestNameReply},
    object_server::SignalEmitter,
};

use crate::{KeptAwake, NAME, PATHS, ScreenSaver};

impl ScreenSaver {
    /// Serves on the session bus until the process exits. Without a bus, or
    /// with another screen saver on it, only windows keep the screen on.
    pub fn start<S: KeptAwake>(remote: Remote<S>) {
        let (tell, locked) = watch::channel(false);
        remote.run(move |session: &mut S| session.tell_locked_to(tell));
        let server = Self {
            holds: Arc::default(),
            report: Arc::new(move |held| {
                remote.run(move |session: &mut S| session.apps_keep_awake(held));
            }),
            locked,
        };
        let spawned = std::thread::Builder::new()
            .name("screensaver".into())
            .spawn(move || server.run());
        if let Err(e) = spawned {
            warn!("screen saver: {e}");
        }
    }

    fn run(self) {
        let served = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(zbus::Error::from)
            .and_then(|runtime| runtime.block_on(self.serve(Builder::session())));
        if let Err(e) = served {
            warn!("screen saver: {e}");
        }
    }

    /// Serves on the bus `builder` connects to, for as long as that lasts.
    pub(crate) async fn serve(self, mut builder: Builder<'static>) -> zbus::Result<()> {
        for path in PATHS {
            builder = builder.serve_at(path, self.clone());
        }
        let connection = builder.build().await?;
        // Before the first app can call, so that none leaves unseen.
        let mut owners = DBusProxy::new(&connection)
            .await?
            .receive_name_owner_changed()
            .await?;
        match connection
            .request_name_with_flags(NAME, RequestNameFlags::DO_NOT_QUEUE)
            .await
        {
            Ok(RequestNameReply::PrimaryOwner | RequestNameReply::AlreadyOwner) => {}
            Ok(_) | Err(zbus::Error::NameTaken) => {
                warn!("another screen saver owns {NAME}; apps can't keep derisk's screen on");
                return Ok(());
            }
            Err(e) => return Err(e),
        }
        let mut locked = self.locked.clone();
        loop {
            tokio::select! {
                changed = owners.next() => {
                    let Some(changed) = changed else { return Ok(()) };
                    let changed = changed.args()?;
                    if changed.new_owner().is_none() {
                        self.change(|holds| holds.gone(changed.name()));
                    }
                }
                told = locked.changed() => {
                    if told.is_err() {
                        return Ok(());
                    }
                    let now = *locked.borrow_and_update();
                    for path in PATHS {
                        Self::active_changed(&SignalEmitter::new(&connection, path)?, now).await?;
                    }
                }
            }
        }
    }
}
