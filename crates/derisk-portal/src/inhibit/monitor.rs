//! Apps that want to know whether the screen is locked.

use std::collections::HashMap;

use ashpd::zbus::{
    self, Connection, Variant, fdo, interface, message::Header, wire::OwnedObjectPath,
};
use tracing::warn;

use super::{Inhibit, SCREEN_SAVER, SCREEN_SAVER_PATH};
use crate::{frontend::Frontend, portal::PATH};

/// The portal's number for a session that runs, the only state derisk tells.
const RUNNING: u32 = 1;

/// `org.freedesktop.impl.portal.Session`, which lasts until the app closes it.
pub(super) struct Session {
    portal: Inhibit,
    path: OwnedObjectPath,
}

impl Session {
    pub(super) fn new(portal: Inhibit, path: OwnedObjectPath) -> Self {
        Self { portal, path }
    }

    /// Whether the screen is locked. No, when nobody says.
    pub(super) async fn locked(connection: &Connection) -> bool {
        let answer = connection
            .call_method(
                Some(SCREEN_SAVER),
                SCREEN_SAVER_PATH,
                Some(SCREEN_SAVER),
                "GetActive",
                &(),
            )
            .await;
        answer.is_ok_and(|answer| answer.body().deserialize().unwrap_or(false))
    }

    /// Tells the app with the session at `path`.
    pub(super) async fn tell(connection: &Connection, path: &OwnedObjectPath, locked: bool) {
        let state = HashMap::from([
            ("screensaver-active", Variant::from(locked)),
            ("session-state", Variant::from(RUNNING)),
        ]);
        let told: zbus::Result<()> = connection
            .emit_signal(
                None::<()>,
                PATH,
                "org.freedesktop.impl.portal.Inhibit",
                "StateChanged",
                &(path, state),
            )
            .await;
        if let Err(e) = told {
            warn!("inhibit: {e}");
        }
    }
}

#[interface(name = "org.freedesktop.impl.portal.Session", crate = "ashpd::zbus")]
impl Session {
    async fn close(&self, #[zbus(header)] header: Header<'_>) -> fdo::Result<()> {
        Frontend::authorize(&self.portal.session, &header).await?;
        self.portal.forget(&self.path).await;
        Ok(())
    }
}
