//! Compositor-side feed and layer handle for the Skydive GPUI overlay.

use std::{
    path::PathBuf,
    sync::{Arc, Condvar, Mutex},
    time::Duration,
};

use derisk_settings_model::SkydivePrefs;
use derisk_skydive::{SkydiveAction, SkydiveUiState, Wire};
use mcsapi_compositor::{GpuiApp, Remote, StopReason};

use super::{super::Session, agent::Agent};

/// Compositor-side state and GPUI wire for the Skydive overlay.
#[derive(Default)]
pub(crate) struct Layer {
    pub(super) feed: Arc<Feed>,
    pub(super) state: SkydiveUiState,
    pub(super) agent: Agent,
    /// Whether the person has the pointer and the keyboard.
    pub(super) taken_over: bool,
    pub(super) prefs: SkydivePrefs,
    /// Where the agent finds the session's agent protocol.
    pub(super) socket: Option<PathBuf>,
}

impl Layer {
    /// Builds the `GpuiApp` passed to `Compositor::skydive_overlay`.
    pub(crate) fn app(&self) -> GpuiApp {
        GpuiApp::new(derisk_skydive::start(self.feed.clone())).assets(derisk_skydive::Assets::new())
    }

    /// Connects interactive overlay clicks and prompts back to the session,
    /// whose agent protocol is on `socket`.
    pub(crate) fn attach(remote: &Remote<Session>, socket: Option<PathBuf>) {
        let target = remote.clone();
        remote.run(move |session: &mut Session| {
            session.skydive.feed.connect(target);
            session.skydive.socket = socket;
        });
    }
}

#[derive(Default)]
pub(super) struct Feed {
    slot: Mutex<Slot>,
    changed: Condvar,
    remote: Mutex<Option<Remote<Session>>>,
}

#[derive(Default)]
struct Slot {
    state: SkydiveUiState,
    version: u64,
    seen: u64,
}

impl Feed {
    fn connect(&self, remote: Remote<Session>) {
        if let Ok(mut slot) = self.remote.lock() {
            *slot = Some(remote);
        }
    }

    pub(super) fn store(&self, state: SkydiveUiState) {
        if let Ok(mut slot) = self.slot.lock()
            && slot.state != state
        {
            slot.state = state;
            slot.version += 1;
            self.changed.notify_all();
        }
    }
}

impl Wire for Feed {
    fn state(&self) -> SkydiveUiState {
        self.slot
            .lock()
            .map_or_else(|_| SkydiveUiState::default(), |s| s.state.clone())
    }

    fn action(&self, action: SkydiveAction) {
        if let Ok(remote) = self.remote.lock()
            && let Some(remote) = remote.as_ref()
        {
            remote.run(move |session: &mut Session| session.skydive_action(action));
        }
    }

    fn wait(&self) {
        let Ok(mut slot) = self.slot.lock() else {
            return;
        };
        if slot.seen == slot.version {
            slot = match self.changed.wait_timeout(slot, Duration::from_secs(1)) {
                Ok((slot, _)) => slot,
                Err(_) => return,
            };
        }
        slot.seen = slot.version;
    }
}

pub(super) fn stop_reason_name(reason: StopReason) -> &'static str {
    match reason {
        StopReason::DoubleEsc => "double_esc",
        StopReason::StopButton => "stop_button",
        StopReason::Hotkey => "hotkey",
        StopReason::Api => "api",
    }
}
