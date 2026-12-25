//! The appearance apps follow, and telling them when it changes.

use std::{
    collections::HashMap,
    path::Path,
    sync::{Arc, RwLock},
    time::Duration,
};

use ashpd::{
    PortalError,
    async_trait::async_trait,
    backend::settings::{SettingsImpl, SettingsSignalEmitter},
    desktop::settings::Namespace,
    zbus::{self, OwnedVariant},
};

use super::{PATH, failed};
use crate::appearance::{self, Appearance};

/// The current appearance, `None` until derisk has published a theme.
pub type Shared = Arc<RwLock<Option<Appearance>>>;

/// `org.freedesktop.impl.portal.Settings`: the appearance keys.
pub struct Settings {
    /// What [`watch_theme`] last read.
    pub appearance: Shared,
}

#[async_trait]
impl SettingsImpl for Settings {
    async fn read_all(
        &self,
        namespaces: Vec<String>,
    ) -> std::result::Result<HashMap<String, Namespace>, PortalError> {
        let mut all = HashMap::new();
        if appearance::requested(&namespaces, appearance::NAMESPACE)
            && let Some(current) = *self.appearance.read().map_err(failed)?
        {
            all.insert(appearance::NAMESPACE.to_owned(), current.namespace());
        }
        Ok(all)
    }

    async fn read(
        &self,
        namespace: &str,
        key: &str,
    ) -> std::result::Result<OwnedVariant, PortalError> {
        let current = *self.appearance.read().map_err(failed)?;
        (namespace == appearance::NAMESPACE)
            .then_some(current)
            .flatten()
            .and_then(|a| a.get(key))
            .ok_or_else(|| PortalError::NotFound(format!("{namespace}.{key}")))
    }

    // ashpd 0.13 never calls this; `watch_theme` emits SettingChanged on the
    // connection itself.
    fn set_signal_emitter(&mut self, _: Arc<dyn SettingsSignalEmitter>) {}
}

/// Re-reads `theme.json` once a second, the same cadence the session polls
/// its settings at, and emits `SettingChanged` for each key that moved.
pub async fn watch_theme(connection: zbus::Connection, shared: Shared) {
    let mut ticker = tokio::time::interval(Duration::from_secs(1));
    loop {
        ticker.tick().await;
        let Some(dir) = std::env::var_os("XDG_RUNTIME_DIR") else {
            continue;
        };
        let path = Path::new(&dir).join("derisk").join("theme.json");
        let Some(now) = tokio::fs::read_to_string(&path)
            .await
            .ok()
            .and_then(|json| Appearance::parse(&json))
        else {
            continue;
        };
        let before = shared.read().ok().and_then(|a| *a);
        if before == Some(now) {
            continue;
        }
        if let Ok(mut current) = shared.write() {
            *current = Some(now);
        }
        for key in now.changed_since(before.as_ref()) {
            let Some(value) = now.get(key) else { continue };
            let _ = connection
                .emit_signal(
                    None::<()>,
                    PATH,
                    "org.freedesktop.impl.portal.Settings",
                    "SettingChanged",
                    &(appearance::NAMESPACE, key, &value),
                )
                .await;
        }
    }
}
