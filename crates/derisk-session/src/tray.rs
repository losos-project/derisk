//! The icons of apps that go on in the background.

use derisk_actions::action::Effect;
use derisk_tray::{Change, Pick, Trayed};

use crate::Session;

impl Trayed for Session {
    fn tray_changed(&mut self, change: Change) {
        if let Some(picks) = change.apply(&mut self.shell.tray) {
            self.tray = Some(picks);
        }
        self.redraw = true;
    }
}

impl Session {
    /// Tells the app behind the tray icon `id` that the person clicked it, or
    /// `entry` of its menu. With no such app, `effect` is only logged.
    pub(super) fn tray_pick(&self, effect: &Effect, id: &str, entry: Option<&String>) {
        let pick = Pick {
            id: id.to_owned(),
            entry: entry.cloned(),
        };
        if self
            .tray
            .as_ref()
            .is_none_or(|picks| picks.send(pick).is_err())
        {
            Self::log_effect(effect);
        }
    }
}
