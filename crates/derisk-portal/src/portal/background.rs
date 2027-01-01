//! `org.freedesktop.impl.portal.Background`: which apps have windows, from
//! the session.
//!
//! ashpd's own answers `GetAppState` with plain numbers where the portal has
//! variants (0.14.3), and xdg-desktop-portal then takes none of it.

use std::{collections::HashMap, time::Duration};

use ashpd::zbus::{
    self, Connection, Variant, fdo, interface, message::Header, wire::OwnedObjectPath,
};
use tokio::runtime::Handle;

use super::PATH;
use crate::{
    agent::{self, Session},
    frontend::Frontend,
};

const NAME: &str = "org.freedesktop.impl.portal.Background";

/// The portal's answer that lets an app run on this once.
const ALLOW_INSTANCE: u32 = 2;

/// The portal interface.
pub struct Background {
    /// The version of the interface that this is.
    version: u32,
    /// Whether it writes autostart files. The frontend does that itself.
    autostart: bool,
    /// Knows the windows. There may be no session.
    session: Option<Session>,
    /// What the socket is read on. The bus calls a portal from elsewhere.
    runtime: Handle,
}

#[interface(name = "org.freedesktop.impl.portal.Background", crate = "ashpd::zbus")]
impl Background {
    #[zbus(property(emits_changed_signal = "const"), name = "version")]
    fn version(&self) -> u32 {
        self.version
    }

    async fn get_app_state(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> fdo::Result<HashMap<String, Variant<'static>>> {
        Frontend::authorize(connection, &header).await?;
        let session = self.session.clone().ok_or_else(Self::alone)?;
        let asked = self.runtime.spawn(session.state());
        let state = asked
            .await
            .map_err(|e| fdo::Error::Failed(e.to_string()))?
            .map_err(fdo::Error::Failed)?;
        Ok(agent::apps(&state)
            .into_iter()
            .map(|(app, seen)| (app, Variant::from(seen as u32)))
            .collect())
    }

    /// The frontend asks only about apps with no stored choice. Allow this
    /// instance and store nothing: a choice nobody made should not show up as
    /// the person's in Settings → Privacy, where they can forbid it.
    #[zbus(out_args("response", "results"))]
    async fn notify_background(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
        handle: OwnedObjectPath,
        app_id: &str,
        name: &str,
    ) -> fdo::Result<(u32, HashMap<&'static str, Variant<'static>>)> {
        Frontend::authorize(connection, &header).await?;
        tracing::info!(%handle, "{name} ({app_id}) is running in the background");
        let results = HashMap::from([("result", Variant::from(ALLOW_INSTANCE))]);
        Ok((0, results))
    }

    /// Deprecated: the frontend writes autostart files itself and no longer
    /// calls this.
    fn enable_autostart(
        &self,
        app_id: &str,
        enable: bool,
        commandline: Vec<String>,
        flags: u32,
    ) -> bool {
        let program = commandline.into_iter().next();
        tracing::debug!(app_id, enable, program, flags, "asks for autostart");
        self.autostart
    }
}

impl Background {
    /// One for the apps of `session`, which is asked on `runtime`.
    #[must_use]
    pub const fn new(session: Option<Session>, runtime: Handle) -> Self {
        Self {
            version: 2,
            autostart: false,
            session,
            runtime,
        }
    }

    fn alone() -> fdo::Error {
        fdo::Error::Failed("there is no derisk session".into())
    }

    /// Serves on `connection` until it closes.
    ///
    /// # Errors
    /// When the bus is gone, or has another object at the portal's path.
    pub async fn serve(self, connection: &Connection) -> zbus::Result<()> {
        let (session, runtime) = (self.session.clone(), self.runtime.clone());
        connection.object_server().at(PATH, self).await?;
        if let Some(session) = session {
            runtime.spawn(Self::watch(connection.clone(), session));
        }
        Ok(())
    }

    /// Asks the session which apps have windows every two seconds and emits
    /// `RunningApplicationsChanged` when that changes, so the frontend looks
    /// again.
    async fn watch(connection: Connection, session: Session) {
        let mut ticker = tokio::time::interval(Duration::from_secs(2));
        let mut before = None;
        loop {
            ticker.tick().await;
            let Ok(state) = session.clone().state().await else {
                continue;
            };
            let now = agent::apps(&state);
            if before.as_ref() == Some(&now) {
                continue;
            }
            let first = before.is_none();
            before = Some(now);
            if !first {
                let _ = connection
                    .emit_signal(None::<()>, PATH, NAME, "RunningApplicationsChanged", &())
                    .await;
            }
        }
    }
}
