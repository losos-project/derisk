//! The pointer over the shell's own surfaces and windows.

use derisk_nearest::Nearest;
use derisk_shell::{privacy_display::Area as CoverArea, shell::PointerOutcome};
use mcsapi_compositor::{Press, canvas::Pos2};

use super::session::Session;

impl Session {
    pub(super) fn chrome_wants_pointer(&self, (x, y): (i32, i32)) -> bool {
        let inside = |g: mcsapi::Geometry| {
            x >= g.loc.x && y >= g.loc.y && x < g.loc.x + g.size.w && y < g.loc.y + g.size.h
        };
        self.lock.is_locked()
            || self.bar_wants_pointer((x, y))
            || self.dialog_open()
            || self.shell.overview_visible()
            || self.shell.palette_visible()
            || self.shell.pending_confirmation().is_some()
            || self.guide_up()
            || self.shell.privacy_cover == Some(CoverArea::Screen)
            // The on-screen keyboard floats over windows, so taps on it must
            // not fall through to the one underneath.
            || self.shell.keyboard_area().is_some_and(inside)
            || self.shell.actions_open()
            || (!self.shell.bars_away()
                && self.shell.dock().is_some_and(|dock| inside(dock.area())))
            || self.shell.snap_assist().is_some_and(|a| inside(a.frame))
            // A click on a notification card is the card's, not that of
            // the window under it, which would come forward and take focus.
            || self
                .ui
                .notification_rects()
                .iter()
                .any(|r| r.contains(Pos2::new(x.nearest(), y.nearest())))
            || !self.startup_done()
    }

    pub(super) fn pointer_down(&mut self, at: (i32, i32), time_ms: u64) -> Press {
        self.keyboard.no_tap();
        if self.lock.is_locked() || self.dialog_open() {
            return Press::Handled;
        }
        match self.shell.pointer_down(at, time_ms) {
            Ok(PointerOutcome::Handled { effects }) => {
                self.perform(effects);
                Press::Handled
            }
            Ok(PointerOutcome::Client { .. } | PointerOutcome::Desktop) | Err(_) => Press::Client,
        }
    }

    pub(super) fn pointer_motion(&mut self, at: (i32, i32)) {
        if !self.lock.is_locked() && !self.shell.swipe_to(at) {
            self.shell.pointer_motion(at);
        }
    }

    pub(super) fn pointer_up(&mut self) {
        if !self.swipe_ends() && !self.lock.is_locked() {
            self.shell.pointer_up();
        }
    }
}
