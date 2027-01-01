//! The top bar, window frames, and how windows are laid out.

use derisk_words::t;

/// Which screen edge the top bar sits on.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum BarPosition {
    /// Along the top edge.
    #[default]
    Top,
    /// Along the bottom edge, like a taskbar.
    Bottom,
}

/// How wide the display's notch is. Displays do not say.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Notch {
    /// As the system found out, if it did.
    #[default]
    Automatic,
    /// This many logical pixels, up to 400, or 0 without one.
    Width(u16),
}

impl Notch {
    /// The same one set by hand, starting from none.
    #[must_use]
    pub const fn by_hand(self) -> Self {
        match self {
            Self::Automatic => Self::Width(0),
            Self::Width(_) => self,
        }
    }
}

impl Default for TopBar {
    fn default() -> Self {
        Self {
            position: BarPosition::Top,
            autohide: false,
            notch: Notch::Automatic,
            shows: BarItems {
                search: true,
                app_name: true,
                battery: true,
            },
            clock: BarClock {
                date: true,
                hours_24: true,
            },
        }
    }
}

impl TopBar {
    /// The display's notch, which the bar's menus make way for.
    #[must_use]
    pub const fn notch(&self) -> Notch {
        self.notch
    }

    /// Sets what is known of the display's notch.
    pub const fn set_notch(&mut self, notch: Notch) {
        self.notch = notch;
    }
}

/// The top bar's place and what it shows.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TopBar {
    /// Top or bottom edge.
    pub position: BarPosition,
    /// Hide the bar until the pointer touches its edge; windows then use
    /// the whole screen.
    pub autohide: bool,
    /// The display's notch, which the bar's menus make way for.
    notch: Notch,
    /// What it shows beside the clock.
    pub shows: BarItems,
    /// The clock.
    pub clock: BarClock,
}

/// What the top bar shows beside its clock.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BarItems {
    /// The search button that opens the command palette.
    pub search: bool,
    /// The focused app's name.
    pub app_name: bool,
    /// The battery level.
    pub battery: bool,
}

/// How the top bar's clock reads.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BarClock {
    /// The date beside the time.
    pub date: bool,
    /// 24 hours instead of AM/PM.
    pub hours_24: bool,
}

/// How window frames look.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WindowStyle {
    /// Radius of the title bar's top corners, 0 to 20 logical pixels.
    pub corner_radius: u8,
    /// A soft shadow under each window (low power mode drops it anyway).
    pub shadows: bool,
}

/// Default tiling layout for new workspaces.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Layout {
    /// Main pane plus a stack, like xmonad's Tall.
    #[default]
    Tall,
    /// One full-size window at a time.
    Monocle,
}

/// Which adaptive profile the shell uses.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Profile {
    /// Pick from the output size.
    #[default]
    Automatic,
    /// Touch-friendly tiling.
    Tablet,
    /// Full desktop.
    Desktop,
}

/// Whether the display has variable refresh rate (VRR, Adaptive-Sync), which
/// lets the shell pick any frame rate instead of a fraction of the refresh
/// rate.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Vrr {
    /// Use what the compositor detects.
    #[default]
    Automatic,
    /// The display has VRR (for example a nested session on a VRR monitor).
    On,
    /// Treat the display as fixed-rate.
    Off,
}

impl Vrr {
    /// Every mode, in display order.
    pub const ALL: [Self; 3] = [Self::Automatic, Self::On, Self::Off];

    /// The mode's label in the Settings app.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Automatic => t!("Automatic"),
            Self::On => t!("On"),
            Self::Off => t!("Off"),
        }
    }

    /// Whether to treat the display as VRR, given what was detected.
    #[must_use]
    pub const fn resolve(self, detected: bool) -> bool {
        match self {
            Self::Automatic => detected,
            Self::On => true,
            Self::Off => false,
        }
    }
}

/// Window management preferences.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DesktopPrefs {
    /// Default layout.
    pub layout: Layout,
    /// Gap between tiled windows in logical pixels, up to 64.
    pub gaps: u8,
    /// Number of workspaces, from 1 to 9.
    pub workspaces: u8,
    /// Adaptive profile.
    pub profile: Profile,
    /// Variable refresh rate.
    pub vrr: Vrr,
    /// Open the Flatpak apps used last ahead of time.
    pub ready_apps: bool,
}
