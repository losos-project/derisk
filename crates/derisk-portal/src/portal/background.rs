//! Which apps have windows, and telling the frontend when that changes.

use std::{collections::HashMap, sync::Arc, time::Duration};

use ashpd::{
    MaybeAppID, PortalError,
    async_trait::async_trait,
    backend::{
        background::{
            Activity, AppState, AutoStartFlags, Background, BackgroundImpl, BackgroundSignalEmitter,
        },
        request::RequestImpl,
    },
    desktop::HandleToken,
    zbus,
};
use serde_json::json;

use super::PATH;
use crate::agent;

/// `org.freedesktop.impl.portal.Background`: which apps have windows, from
/// the session.
pub struct Apps;

#[async_trait]
impl RequestImpl for Apps {
    async fn close(&self, _token: HandleToken) {}
}

#[async_trait]
impl BackgroundImpl for Apps {
    async fn get_app_state(
        &self,
    ) -> std::result::Result<HashMap<MaybeAppID, AppState>, PortalError> {
        let state = agent::call(json!({"method": "state"}))
            .await
            .map_err(PortalError::Failed)?;
        Ok(agent::apps(&state)
            .into_iter()
            .map(|(app, seen)| {
                let state = match seen {
                    agent::Visibility::Active => AppState::Active,
                    agent::Visibility::Running => AppState::Running,
                };
                (MaybeAppID::from(app), state)
            })
            .collect())
    }

    async fn notify_background(
        &self,
        _token: HandleToken,
        app_id: MaybeAppID,
        name: &str,
    ) -> std::result::Result<Background, PortalError> {
        // The frontend asks only about apps with no stored choice. Allow this
        // instance and store nothing: a choice nobody made should not show
        // up as the person's in Settings → Privacy, where they can forbid it.
        tracing::info!("{name} ({app_id}) is running in the background");
        Ok(Background::new(Activity::AllowInstance))
    }

    async fn enable_autostart(
        &self,
        _app_id: MaybeAppID,
        _enable: bool,
        _commandline: Vec<String>,
        _flags: AutoStartFlags,
    ) -> std::result::Result<bool, PortalError> {
        // Deprecated: the frontend writes autostart files itself and no
        // longer calls this.
        Ok(false)
    }

    fn set_signal_emitter(&mut self, _: Arc<dyn BackgroundSignalEmitter>) {}
}

/// Asks the session which apps have windows every two seconds and emits
/// `RunningApplicationsChanged` when that changes, so the frontend looks
/// again.
pub async fn watch_apps(connection: zbus::Connection) {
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
                .emit_signal(
                    None::<()>,
                    PATH,
                    "org.freedesktop.impl.portal.Background",
                    "RunningApplicationsChanged",
                    &(),
                )
                .await;
        }
    }
}
