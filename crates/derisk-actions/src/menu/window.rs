//! The shell's own "Window" menu and what its items do.

use derisk_bar::{Menu, MenuEntry};
use derisk_words::{Words, mark, t};

use crate::action::Action;
use derisk_geom::snap::SnapZone;

/// Prefix of item IDs handled by the shell rather than the app.
pub const SHELL_PREFIX: &str = "derisk.";

/// The title of the shell's Window menu.
pub(super) const WINDOW: &str = mark!("Window");

/// The shell's own "Window" menu, appended after every app's menus.
#[must_use]
pub fn window_menu() -> Menu {
    Menu {
        title: Words::of(WINDOW).into(),
        entries: vec![
            MenuEntry::item("derisk.minimize", t!("Minimize")).with_shortcut("Super+↓"),
            MenuEntry::item("derisk.maximize", t!("Maximize")).with_shortcut("Super+↑"),
            MenuEntry::item("derisk.fullscreen", t!("Full Screen")).with_shortcut("F11"),
            MenuEntry::Submenu {
                label: t!("Snap").into(),
                entries: vec![
                    MenuEntry::item("derisk.snap.left", t!("Left Half")).with_shortcut("Super+←"),
                    MenuEntry::item("derisk.snap.right", t!("Right Half")).with_shortcut("Super+→"),
                    MenuEntry::item("derisk.snap.top_left", t!("Top Left"))
                        .with_shortcut("Super+W Q"),
                    MenuEntry::item("derisk.snap.top_right", t!("Top Right"))
                        .with_shortcut("Super+W E"),
                    MenuEntry::item("derisk.snap.bottom_left", t!("Bottom Left"))
                        .with_shortcut("Super+W Z"),
                    MenuEntry::item("derisk.snap.bottom_right", t!("Bottom Right"))
                        .with_shortcut("Super+W C"),
                ],
            },
            MenuEntry::item("derisk.tile", t!("Tile")).with_shortcut("Super+T"),
            MenuEntry::item("derisk.float", t!("Float")).with_shortcut("Super+F"),
            MenuEntry::item("derisk.promote", t!("Make Main Window"))
                .with_shortcut("Super+Shift+Enter"),
            MenuEntry::item("derisk.keep_on_top", t!("Keep on Top")).with_shortcut("Super+Shift+T"),
            MenuEntry::Separator,
            MenuEntry::item("derisk.overview", t!("Overview")).with_shortcut("Super"),
            MenuEntry::item("derisk.close", t!("Close")).with_shortcut("Alt+F4"),
        ],
    }
}

/// Maps a shell menu item ID to the action it performs on `window`.
#[must_use]
pub fn shell_action(item: &str, window: u64) -> Option<Action> {
    let window = Some(window);
    let snap = |zone| Action::Snap { window, zone };
    Some(match item.strip_prefix(SHELL_PREFIX)? {
        "minimize" => Action::Minimize { window },
        "maximize" => Action::ToggleMaximize { window },
        "fullscreen" => Action::Fullscreen { window, on: None },
        "close" => Action::Close { window },
        "tile" => Action::Tile { window },
        "float" => Action::Float { window },
        "promote" => Action::Promote,
        "keep_on_top" => Action::KeepOnTop { window, on: None },
        "overview" => Action::Overview { visible: None },
        "snap.left" => snap(SnapZone::Left),
        "snap.right" => snap(SnapZone::Right),
        "snap.top_left" => snap(SnapZone::TopLeft),
        "snap.top_right" => snap(SnapZone::TopRight),
        "snap.bottom_left" => snap(SnapZone::BottomLeft),
        "snap.bottom_right" => snap(SnapZone::BottomRight),
        _ => return None,
    })
}
