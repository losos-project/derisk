//! How a window was placed before it was maximized or went fullscreen.

use super::window::Mode;
use derisk_geom::snap::SnapZone;

/// The modes a window goes back to.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Before {
    maximize: Option<Mode>,
    fullscreen: Option<Mode>,
}

impl Before {
    /// Where a maximized window goes back to.
    pub(super) fn maximize(self) -> Mode {
        self.maximize.unwrap_or(Mode::Tiled)
    }

    /// Where a fullscreen window goes back to.
    pub(super) fn fullscreen(self) -> Mode {
        self.fullscreen.unwrap_or(Mode::Tiled)
    }

    /// Keeps what still counts as the window goes from `old` to `new`.
    pub(super) fn change(&mut self, old: Mode, new: Mode) {
        let usual = match old {
            Mode::Fullscreen => self.fullscreen(),
            mode => mode,
        };
        let zone = SnapZone::Maximize;
        let maximized = Mode::Snapped { zone };
        self.fullscreen = (new == Mode::Fullscreen).then_some(usual);
        self.maximize = match new {
            Mode::Fullscreen => self.maximize,
            _ if new != maximized => None,
            _ if usual == maximized => self.maximize,
            _ => Some(usual),
        };
    }

    /// Each of the modes kept.
    pub(super) fn modes(&mut self) -> impl Iterator<Item = &mut Mode> {
        self.maximize.iter_mut().chain(&mut self.fullscreen)
    }
}
