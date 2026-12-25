//! Every rebindable shortcut, with its group, label and default keys.

use super::Keys;

/// A group of shortcuts, for the Settings page and the shortcuts overlay.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Group {
    /// The palette, the overview and the desktop as a whole.
    Desktop,
    /// The focused window.
    Windows,
    /// Opening apps.
    Apps,
    /// Locking, suspending, logging out.
    Session,
}

impl Group {
    /// Every group, in the order they are shown.
    pub const ALL: [Self; 4] = [Self::Desktop, Self::Windows, Self::Apps, Self::Session];

    /// The group's heading.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Desktop => "Desktop",
            Self::Windows => "Windows",
            Self::Apps => "Apps",
            Self::Session => "Session",
        }
    }
}

macro_rules! shortcuts {
    ($($(#[doc = $doc:literal])* $name:ident = $id:literal, $group:ident, $label:literal, $keys:literal;)*) => {
        /// A rebindable shortcut.
        #[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, PartialOrd, Ord)]
        pub enum Shortcut {
            $($(#[doc = $doc])* $name,)*
        }

        impl Shortcut {
            /// Every shortcut, in the Settings app's order.
            pub const ALL: [Self; [$(Self::$name),*].len()] = [$(Self::$name),*];

            /// The ID in `shortcut.<id>`.
            pub const fn id(self) -> &'static str {
                match self {
                    $(Self::$name => $id,)*
                }
            }

            /// What it does, for the Settings app and the shortcuts overlay.
            pub const fn label(self) -> &'static str {
                match self {
                    $(Self::$name => $label,)*
                }
            }

            /// Which heading it is listed under.
            pub const fn group(self) -> Group {
                match self {
                    $(Self::$name => Group::$group,)*
                }
            }

            /// The keys it has until rebound.
            pub fn default_keys(self) -> Keys {
                let text = match self {
                    $(Self::$name => $keys,)*
                };
                Keys::parse(text).expect("default shortcuts parse")
            }
        }
    };
}

// The single chords follow GNOME's and Windows' habits where one exists
// (Super+L locks, Super+E opens files, Super+D shows the desktop, Alt+F10
// maximizes), and a tiling desktop's for the terminal: Super+Enter, as i3
// and sway bind it, with the main-pane swap it used to do moved to
// Super+Shift+Enter. The sequences group what has no
// such habit under one prefix each: Super+W for where a window goes,
// Super+O for opening an app, Super+X for the session, as Windows' Super+X
// menu holds shut down and sign out.
shortcuts! {
    /// Toggle the command palette.
    Palette = "palette", Desktop, "Command palette", "Super+Space";
    /// Toggle the overview.
    Overview = "overview", Desktop, "Overview", "Super+A";
    /// Show the keyboard shortcuts.
    Help = "help", Desktop, "Keyboard shortcuts", "Super+/";
    /// Minimize every window, or bring them back.
    ShowDesktop = "show_desktop", Desktop, "Show the desktop", "Super+D";
    /// Save a picture of the screen.
    Screenshot = "screenshot", Desktop, "Take a screenshot", "Print";
    /// Switch to the monocle layout.
    Monocle = "monocle", Desktop, "Monocle layout", "Super+M";
    /// Switch to the tall layout.
    Tall = "tall", Desktop, "Tall layout", "Super+Shift+M";
    /// Focus the next window.
    FocusNext = "focus_next", Windows, "Focus next window", "Super+J";
    /// Focus the previous window.
    FocusPrevious = "focus_previous", Windows, "Focus previous window", "Super+K";
    /// Move the focused window to the main pane.
    Promote = "promote", Windows, "Move to main pane", "Super+Shift+Enter";
    /// Close the focused window.
    Close = "close", Windows, "Close window", "Super+Q";
    /// Minimize the focused window.
    Minimize = "minimize", Windows, "Minimize window", "Super+H";
    /// Maximize the focused window, or restore it.
    Maximize = "maximize", Windows, "Maximize or restore window", "Alt+F10";
    /// Float the focused window.
    Float = "float", Windows, "Float window", "Super+F";
    /// Tile the focused window.
    Tile = "tile", Windows, "Tile window", "Super+T";
    /// Keep the focused window on top, or stop.
    KeepOnTop = "keep_on_top", Windows, "Keep window on top", "Super+Shift+T";
    /// Snap the focused window to the left half.
    SnapLeft = "snap_left", Windows, "Snap to the left half", "Super+W Left";
    /// Snap the focused window to the right half.
    SnapRight = "snap_right", Windows, "Snap to the right half", "Super+W Right";
    /// Snap the focused window to the top-left quarter.
    SnapTopLeft = "snap_top_left", Windows, "Snap to the top left", "Super+W Q";
    /// Snap the focused window to the top-right quarter.
    SnapTopRight = "snap_top_right", Windows, "Snap to the top right", "Super+W E";
    /// Snap the focused window to the bottom-left quarter.
    SnapBottomLeft = "snap_bottom_left", Windows, "Snap to the bottom left", "Super+W Z";
    /// Snap the focused window to the bottom-right quarter.
    SnapBottomRight = "snap_bottom_right", Windows, "Snap to the bottom right", "Super+W C";
    /// Open Files.
    Files = "files", Apps, "Files", "Super+E";
    /// Open Settings.
    Settings = "settings", Apps, "Settings", "Super+I";
    /// Open a terminal.
    Terminal = "terminal", Apps, "Terminal", "Super+Enter";
    /// Open the Text Editor.
    Editor = "editor", Apps, "Text Editor", "Super+O E";
    /// Open the System Monitor.
    Monitor = "monitor", Apps, "System Monitor", "Super+O M";
    /// Open the Calculator.
    Calculator = "calculator", Apps, "Calculator", "Super+O C";
    /// Open Machines.
    Machines = "machines", Apps, "Machines", "Super+O V";
    /// Lock the screen.
    Lock = "lock", Session, "Lock the screen", "Super+L";
    /// Lock, and show the login screen for someone else.
    SwitchUser = "switch_user", Session, "Switch user", "Super+X U";
    /// Suspend.
    Suspend = "suspend", Session, "Suspend", "Super+X S";
    /// Log out, after asking.
    LogOut = "log_out", Session, "Log out", "Super+X O";
    /// Restart, after asking.
    Reboot = "reboot", Session, "Restart", "Super+X R";
    /// Power off, after asking.
    PowerOff = "power_off", Session, "Power off", "Super+X P";
}

impl Shortcut {
    pub(super) fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.id() == id)
    }
}
