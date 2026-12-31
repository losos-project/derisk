//! Compositor-side feed and layer handle for the Enhanced Assistance GPUI overlay.

use std::{
    path::PathBuf,
    sync::{Arc, Condvar, Mutex},
    time::Duration,
};

use derisk_enhanced_assistance::{EnhancedAssistanceAction, EnhancedAssistanceUiState, Wire};
use derisk_settings_model::EnhancedAssistancePrefs;
use mcsapi_compositor::{GpuiApp, Remote, StopReason};

use super::{super::Session, agent::Agent};

/// Compositor-side state and GPUI wire for the Enhanced Assistance overlay.
#[derive(Default)]
pub(crate) struct Layer {
    pub(super) feed: Arc<Feed>,
    pub(super) state: EnhancedAssistanceUiState,
    pub(super) agent: Agent,
    /// Whether the person has the pointer and the keyboard.
    pub(super) taken_over: bool,
    pub(super) prefs: EnhancedAssistancePrefs,
    /// Where the agent finds the session's agent protocol.
    pub(super) socket: Option<PathBuf>,
}

impl Layer {
    /// Builds the `GpuiApp` passed to `Compositor::enhanced_assistance_overlay`.
    pub(crate) fn app(&self) -> GpuiApp {
        GpuiApp::new(derisk_enhanced_assistance::start(self.feed.clone()))
            .assets(derisk_enhanced_assistance::Assets::new())
    }

    /// Connects interactive overlay clicks and prompts back to the session,
    /// whose agent protocol is on `socket`.
    pub(crate) fn attach(remote: &Remote<Session>, socket: Option<PathBuf>) {
        let target = remote.clone();
        remote.run(move |session: &mut Session| {
            session.enhanced_assistance.feed.connect(target);
            session.enhanced_assistance.socket = socket;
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
    state: EnhancedAssistanceUiState,
    version: u64,
    seen: u64,
}

impl Feed {
    fn connect(&self, remote: Remote<Session>) {
        if let Ok(mut slot) = self.remote.lock() {
            *slot = Some(remote);
        }
    }

    pub(super) fn store(&self, state: EnhancedAssistanceUiState) {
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
    fn state(&self) -> EnhancedAssistanceUiState {
        self.slot.lock().map_or_else(
            |_| EnhancedAssistanceUiState::default(),
            |s| s.state.clone(),
        )
    }

    fn action(&self, action: EnhancedAssistanceAction) {
        if let Ok(remote) = self.remote.lock()
            && let Some(remote) = remote.as_ref()
        {
            remote.run(move |session: &mut Session| session.enhanced_assistance_action(action));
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
