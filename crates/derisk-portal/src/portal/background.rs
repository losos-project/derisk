//! `org.freedesktop.impl.portal.Background`: which apps have windows, from
//! the session.
//!
//! ashpd's own answers `GetAppState` with plain numbers where the portal has
//! variants (0.14.3), and xdg-desktop-portal then takes none of it.

use std::{collections::HashMap, time::Duration};

use ashpd::zbus::{
    self, Connection, Variant, fdo, interface, message::Header, wire::OwnedObjectPath,
};
use serde_json::json;

use super::PATH;
use crate::{agent, frontend::Frontend};

const NAME: &str = "org.freedesktop.impl.portal.Background";

/// The portal's answer that lets an app run on this once.
const ALLOW_INSTANCE: u32 = 2;

/// The portal interface.
pub struct Background;

#[interface(name = "org.freedesktop.impl.portal.Background", crate = "ashpd::zbus")]
impl Background {
    #[zbus(property(emits_changed_signal = "const"), name = "version")]
    fn version(&self) -> u32 {
        2
    }

    async fn get_app_state(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> fdo::Result<HashMap<String, Variant<'static>>> {
        Frontend::authorize(connection, &header).await?;
        let state = agent::call(json!({"method": "state"}))
            .await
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
        _handle: OwnedObjectPath,
        app_id: String,
        name: String,
    ) -> fdo::Result<(u32, HashMap<&'static str, Variant<'static>>)> {
        Frontend::authorize(connection, &header).await?;
        tracing::info!("{name} ({app_id}) is running in the background");
        let results = HashMap::from([("result", Variant::from(ALLOW_INSTANCE))]);
        Ok((0, results))
    }

    /// Deprecated: the frontend writes autostart files itself and no longer
    /// calls this.
    fn enable_autostart(
        &self,
        _app_id: String,
        _enable: bool,
        _commandline: Vec<String>,
        _flags: u32,
    ) -> bool {
        false
    }
}

impl Background {
    /// Serves on `connection` until it closes.
    pub async fn serve(self, connection: &Connection) -> zbus::Result<()> {
        connection.object_server().at(PATH, self).await?;
        tokio::spawn(Self::watch(connection.clone()));
        Ok(())
    }

    /// Asks the session which apps have windows every two seconds and emits
    /// `RunningApplicationsChanged` when that changes, so the frontend looks
    /// again.
    async fn watch(connection: Connection) {
        let mut ticker = tokio::time::interval(Duration::from_secs(2));
        let mut before = None;
        loop {
            ticker.tick().await;
            let Ok(state) = agent::call(json!({"method": "state"})).await else {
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
