//! The bar along the bottom of a narrow screen: three buttons, and over them
//! what the focused app can do.

use derisk_bar::Menu;
use mcsapi::{Geometry, WindowId};

use super::Shell;
use derisk_geom::geom::rect;

/// Where the dock is, and how high its parts are, in logical pixels.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Dock {
    screen: Geometry,
    buttons: i32,
    actions: i32,
}

impl Dock {
    /// Up to this many menus stand side by side. More are folded into a
    /// panel, of which only the handle shows until it is pulled up.
    #[must_use]
    pub const fn most_standing() -> usize {
        4
    }

    /// The dock of `screen` for an app with this many `menus`, larger for
    /// fingers than for a pointer.
    fn new(screen: Geometry, menus: usize, touch: bool) -> Self {
        let sized = |fingers, pointer| if touch { fingers } else { pointer };
        let actions = match menus {
            0 => 0,
            _ if menus <= Self::most_standing() => sized(44, 32),
            _ => sized(24, 18),
        };
        Self {
            screen,
            buttons: sized(48, 36),
            actions,
        }
    }

    /// How high its three buttons are, at the very bottom.
    #[must_use]
    pub const fn buttons(self) -> i32 {
        self.buttons
    }

    /// How high what stands over them is: the menus, or the panel's handle.
    #[must_use]
    pub const fn actions(self) -> i32 {
        self.actions
    }

    /// How much of the screen it takes from the windows.
    #[must_use]
    pub const fn height(self) -> i32 {
        self.buttons + self.actions
    }

    /// Where it is while the actions are not pulled up.
    #[must_use]
    pub fn area(self) -> Geometry {
        let (at, size) = (self.screen.loc, self.screen.size);
        let top = at.y + size.h - self.height();
        rect(at.x, top, size.w, self.height())
    }

    /// Where the button `index` of the three is, from the left: the overview,
    /// the search and the app's actions.
    #[must_use]
    pub fn button(self, index: i32) -> Geometry {
        let (at, size) = (self.screen.loc, self.screen.size);
        let width = size.w / 3;
        let top = at.y + size.h - self.buttons;
        rect(at.x + index * width, top, width, self.buttons)
    }
}

impl Shell {
    /// The bar along the bottom of the main monitor, if that is narrow.
    #[must_use]
    pub fn dock(&self) -> Option<Dock> {
        let profile = self.profile();
        profile.is_tight().then(|| {
            let window = self.focused().map(WindowId::get);
            let menus = window.map_or(0, |window| self.menus.count(window));
            Dock::new(self.output(), menus, profile.touch)
        })
    }

    /// What the focused app can do, as a narrow screen lists it: its own menu
    /// comes first, like the others.
    #[must_use]
    pub fn actions(&self) -> Vec<Menu> {
        let window = self.focused().map(WindowId::get);
        self.menus.narrow(window).collect()
    }

    /// Whether the focused app's actions are pulled up over its window.
    #[must_use]
    pub fn actions_open(&self) -> bool {
        self.actions_of.is_some() && self.actions_of == self.focused()
    }

    /// Pulls the focused app's actions up, or folds them. The palette and the
    /// keyboard, which would cover them, go.
    pub fn open_actions(&mut self, open: bool) {
        self.actions_of = self.focused().filter(|_| open && self.dock().is_some());
        if self.actions_of.is_some() {
            self.clear_for_actions();
        }
    }
}
