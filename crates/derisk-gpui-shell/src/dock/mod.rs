//! The bar along the bottom of a narrow screen, drawn by GPUI inside the
//! session's compositor: the overview, the search and the focused app's
//! actions, which are pulled up over its window.

mod buttons;
mod panel;
mod render;
mod view;

use derisk_bar::Menu;
use derisk_gpui_kit::{glyph::Glyphs, walk::Stops};
use gpui::{Pixels, Subscription};

use crate::overlay::Answers;

/// How large the dock's parts are, in logical pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sizes {
    width: f32,
    buttons: f32,
    actions: f32,
    most: f32,
}

impl Sizes {
    /// As wide as the screen, its three `buttons` and the `actions` over
    /// them this high, and at `most` this high with the actions pulled up.
    #[must_use]
    pub const fn new(width: f32, (buttons, actions): (f32, f32), most: f32) -> Self {
        Self {
            width,
            buttons,
            actions,
            most,
        }
    }

    /// How high it is while the actions are folded.
    #[must_use]
    pub const fn folded(self) -> f32 {
        self.buttons + self.actions
    }

    /// How high the list of actions may be.
    const fn list(self) -> f32 {
        (self.most - self.folded()).max(0.0)
    }
}

/// What is open over the focused window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Over {
    /// Nothing.
    #[default]
    Nothing,
    /// The overview.
    Overview,
    /// The search.
    Search,
    /// The app's actions.
    Actions,
}

/// What is shown.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Dock {
    sizes: Sizes,
    standing: bool,
    over: Over,
    window: Option<u64>,
    menus: Vec<Menu>,
}

impl Dock {
    /// A dock of these sizes for a screen that shows nothing but the desktop.
    #[must_use]
    pub fn new(sizes: Sizes, over: Over) -> Self {
        Self {
            sizes,
            over,
            ..Self::default()
        }
    }

    /// With the `menus` of `window`, which stand side by side over the
    /// buttons if they are `standing`, and are folded into a panel if not.
    #[must_use]
    pub fn of(self, window: u64, menus: Vec<Menu>, standing: bool) -> Self {
        Self {
            window: Some(window),
            menus,
            standing,
            ..self
        }
    }

    /// How large its parts are.
    #[must_use]
    pub const fn sizes(&self) -> Sizes {
        self.sizes
    }

    /// Whether its menus stand side by side.
    #[must_use]
    pub const fn is_standing(&self) -> bool {
        self.standing
    }

    /// Whether the app's actions are pulled up.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.over == Over::Actions
    }
}

/// What the person did to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reply {
    /// Pressed the left button.
    Overview,
    /// Pressed the middle button.
    Search,
    /// Pulled the actions up, or folded them.
    Open(bool),
    /// Opened the menu of `window` with this title, which its app may fill
    /// in only now.
    Opens {
        /// The window.
        window: u64,
        /// The menu.
        title: String,
    },
    /// Picked an item.
    Pick {
        /// The window the menu belongs to.
        window: u64,
        /// The item.
        item: String,
    },
}

/// The window's root.
pub struct DockView {
    dock: Option<Dock>,
    glyphs: Glyphs,
    /// The menu whose entries show while the actions are pulled up.
    chosen: Option<usize>,
    /// Where the press that may pull them up or fold them began.
    pulled: Option<Pixels>,
    stops: Stops,
    walk: Option<Subscription>,
    answers: Answers<Reply>,
}
