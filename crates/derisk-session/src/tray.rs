//! The icons of apps that go on in the background.

use std::time::{Duration, Instant};

use derisk_actions::action::Effect;
use derisk_tray::{Change, Origin, Pick, Trayed};
use tokio::sync::mpsc::UnboundedSender;

use crate::Session;

/// What the session knows of the tray, beside the icons.
#[derive(Default)]
pub(super) struct Tray {
    /// Where clicks go, once apps can put icons there.
    picks: Option<UnboundedSender<Pick>>,
    /// The program that was clicked last, and when.
    clicked: Option<(Origin, Instant)>,
}

impl Tray {
    /// How long after a click its app may still bring a window forward.
    const PATIENCE: Duration = Duration::from_secs(5);

    /// Whether the person just clicked the icon, or an entry of the menu, of
    /// the program that `process` belongs to.
    pub(super) fn just_clicked(&self, process: u32) -> bool {
        self.clicked
            .as_ref()
            .is_some_and(|(origin, at)| at.elapsed() < Self::PATIENCE && origin.owns(process))
    }
}

impl Trayed for Session {
    fn tray_changed(&mut self, change: Change) {
        if let Change::Clicked(origin) = change {
            self.tray.clicked = Some((origin, Instant::now()));
            return;
        }
        if let Some(picks) = change.apply(&mut self.shell.tray) {
            self.tray.picks = Some(picks);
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
        let picks = self.tray.picks.as_ref();
        if picks.is_none_or(|picks| picks.send(pick).is_err()) {
            Self::log_effect(effect);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_clicked_app_may_come_forward() {
        let mut tray = Tray::default();
        let own = std::process::id();
        assert!(!tray.just_clicked(own));
        tray.clicked = Some((Origin::of(Some(own)), Instant::now()));
        assert!(tray.just_clicked(own) && !tray.just_clicked(1));
        let long_ago = Instant::now().checked_sub(Tray::PATIENCE);
        tray.clicked = long_ago.map(|at| (Origin::of(Some(own)), at));
        assert!(!tray.just_clicked(own));
    }
}
