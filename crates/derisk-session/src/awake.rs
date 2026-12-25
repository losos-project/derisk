//! What keeps the session awake while nobody uses it, and what that stops.
//!
//! A window on screen can hold an idle inhibitor, which the compositor
//! knows and swayidle hears nothing of. An app can also ask over D-Bus
//! ([`derisk_screensaver`]), which the compositor doesn't know, so while one
//! does swayidle runs without timeouts and only locks before sleep.
//!
//! A locked screen shows no app, so what apps ask for counts only until the
//! person locks it. That also ends what an app never lets go of.

use derisk_screensaver::KeptAwake;
use derisk_settings_model::Power;
use tokio::sync::watch;

use super::session::Session;

/// Who keeps the session awake.
#[derive(Default)]
pub(super) struct Awake {
    /// A window on screen.
    pub(super) window: bool,
    /// An app, over D-Bus.
    app: bool,
    /// Where apps hear whether the session is locked.
    locked: Option<watch::Sender<bool>>,
}

impl Awake {
    pub(super) fn any(&self) -> bool {
        self.window || self.app
    }

    /// The Power settings to run swayidle with: `power`, or no timeouts while
    /// an app asks for the screen to stay on and it isn't `locked`.
    pub(super) fn timeouts(&self, power: Power, locked: bool) -> Power {
        if !self.app || locked {
            return power;
        }
        Power {
            dim_after_min: 0,
            lock_after_min: 0,
            suspend_after_min: 0,
            ..power
        }
    }
}

impl KeptAwake for Session {
    /// An app asked for the screen to stay on, or the last one that did no
    /// longer does. swayidle starts anew, so its minutes count from here, and
    /// can't say any more that a dimmed screen is in use again.
    fn apps_keep_awake(&mut self, held: bool) {
        self.awake.app = held;
        self.shell.kept_awake = self.awake.any();
        self.shell.dimmed = false;
        self.redraw = true;
        self.sync_idle();
    }

    /// Tells `apps` from now on when the session is locked or unlocked.
    fn tell_locked_to(&mut self, apps: watch::Sender<bool>) {
        self.awake.locked = Some(apps);
    }
}

impl Session {
    /// A window on screen holds an idle inhibitor, or none does any more.
    pub(super) fn window_keeps_awake(&mut self, held: bool) {
        self.awake.window = held;
        self.shell.kept_awake = self.awake.any();
    }

    /// Whether a lock screen, derisk's or another's, covers the session.
    pub(super) fn covered(&self) -> bool {
        self.lock.is_locked() || self.locked_elsewhere
    }

    /// Run on each tick.
    pub(super) fn tell_locked(&self) {
        let now = self.covered();
        if let Some(apps) = &self.awake.locked {
            apps.send_if_modified(|before| std::mem::replace(before, now) != now);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_apps_stop_the_timeouts() {
        let power = derisk_settings_model::Settings::default().power;
        let window = Awake {
            window: true,
            ..Awake::default()
        };
        assert!(window.any());
        // The compositor holds them back itself.
        assert_eq!(window.timeouts(power, false), power);

        let app = Awake {
            app: true,
            ..Awake::default()
        };
        assert!(app.any());
        assert_eq!(
            derisk_actions::idle::argv(&app.timeouts(power, false)).join(" "),
            "swayidle -w before-sleep echo sleep; timeout 5 head -n 1 >/dev/null"
        );
        assert_eq!(app.timeouts(power, true), power);
    }
}
