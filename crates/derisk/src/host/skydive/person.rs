//! What the person decides about Skydive: when they take over, whether it
//! may go on, where its pill is, and its settings.

use derisk_settings::{Settings, SkydivePrefs};
use derisk_skydive::PillPlace;
use mcsapi_compositor::{Command, StopReason};
use tracing::warn;

use super::super::Session;
use crate::{
    computer,
    ipc::skydive::{skydive_paused_event, skydive_reviewed_event, skydive_settings_event},
};

impl Session {
    /// The person took the pointer and the keyboard, or gave them back.
    pub(in crate::host) fn on_skydive_taken_over(&mut self, taken: bool) {
        self.skydive.taken_over = taken;
        self.skydive_tell(&skydive_paused_event(taken));
    }

    /// The screen was locked, here or by another locker. Nobody is there to
    /// see what Skydive does or that its microphone is on, so it ends.
    pub(in crate::host) fn skydive_locked(&mut self) {
        if self.skydive.state.active {
            self.skydive_stop(StopReason::Api);
        }
    }

    /// The person answered what the agent asked. A press on a question that
    /// was taken back meanwhile answers nothing.
    pub(super) fn skydive_reviewed(&mut self, allowed: bool) {
        if self.skydive.state.review.take().is_some() {
            self.sync_skydive();
            self.skydive_tell(&skydive_reviewed_event(allowed));
        }
    }

    pub(super) fn skydive_move_pill(&mut self, place: PillPlace) {
        self.skydive.state.pill = Some(place);
        self.sync_skydive();
    }

    /// Moves the pill to `place` for this session and the next ones.
    pub(super) fn skydive_drop_pill(&mut self, place: PillPlace) {
        self.skydive_move_pill(place);
        let Some(path) = self.settings.path() else {
            return;
        };
        let saved = Settings::load(path).and_then(|(mut settings, _)| {
            settings.skydive.pill = Some(place);
            settings.save(path)
        });
        if let Err(error) = saved {
            warn!(%error, "cannot keep where Skydive's pill is");
        }
    }

    /// Takes up Skydive's settings, at the start and when they change.
    pub(in crate::host) fn skydive_configure(&mut self, prefs: &SkydivePrefs) {
        let hotkey = prefs
            .shortcut
            .and_then(|chord| computer::parse_chord(&chord.to_string()).ok());
        self.commands.push(Command::SetSkydiveHotkey(hotkey));
        self.skydive_tell(&skydive_settings_event(prefs));
        self.skydive.prefs = prefs.clone();
        self.skydive.state.pill = prefs.pill;
        self.sync_skydive();
    }
}
