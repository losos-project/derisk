//! What the person decides about Enhanced Assistance: when they take over, whether it
//! may go on, where its pill is, and its settings.

use derisk_enhanced_assistance::PillPlace;
use derisk_settings_model::{EnhancedAssistancePrefs, Settings};
use mcsapi_compositor::{Command, StopReason};
use tracing::warn;

use super::super::Session;
use derisk_ipc::ipc::enhanced_assistance::{
    enhanced_assistance_paused_event, enhanced_assistance_reviewed_event,
    enhanced_assistance_settings_event,
};
use derisk_services::computer;

impl Session {
    /// The person took the pointer and the keyboard, or gave them back.
    pub(crate) fn on_enhanced_assistance_taken_over(&mut self, taken: bool) {
        self.enhanced_assistance.taken_over = taken;
        self.enhanced_assistance_tell(&enhanced_assistance_paused_event(taken));
    }

    /// The screen was locked, here or by another locker. Nobody is there to
    /// see what Enhanced Assistance does or that its microphone is on, so it ends.
    pub(crate) fn enhanced_assistance_locked(&mut self) {
        if self.enhanced_assistance.state.active {
            self.enhanced_assistance_stop(StopReason::Api);
        }
    }

    /// The person answered what the agent asked. A press on a question that
    /// was taken back meanwhile answers nothing.
    pub(super) fn enhanced_assistance_reviewed(&mut self, allowed: bool) {
        if self.enhanced_assistance.state.review.take().is_some() {
            self.sync_enhanced_assistance();
            self.enhanced_assistance_tell(&enhanced_assistance_reviewed_event(allowed));
        }
    }

    pub(super) fn enhanced_assistance_move_pill(&mut self, place: PillPlace) {
        self.enhanced_assistance.state.pill = Some(place);
        self.sync_enhanced_assistance();
    }

    /// Moves the pill to `place` for this session and the next ones.
    pub(super) fn enhanced_assistance_drop_pill(&mut self, place: PillPlace) {
        self.enhanced_assistance_move_pill(place);
        let Some(path) = self.settings.path() else {
            return;
        };
        let saved = Settings::load(path).and_then(|(mut settings, _)| {
            settings.enhanced_assistance.pill = Some(place);
            settings.save(path)
        });
        if let Err(error) = saved {
            warn!(%error, "cannot keep where Enhanced Assistance's pill is");
        }
    }

    /// Takes up Enhanced Assistance's settings, at the start and when they change.
    pub(crate) fn enhanced_assistance_configure(&mut self, prefs: &EnhancedAssistancePrefs) {
        let hotkey = prefs
            .shortcut
            .and_then(|chord| computer::parse_chord(&chord.to_string()).ok());
        self.commands
            .push(Command::SetEnhancedAssistanceHotkey(hotkey));
        self.enhanced_assistance_tell(&enhanced_assistance_settings_event(prefs));
        self.enhanced_assistance.prefs = prefs.clone();
        self.enhanced_assistance.state.pill = prefs.pill;
        self.sync_enhanced_assistance();
    }
}
