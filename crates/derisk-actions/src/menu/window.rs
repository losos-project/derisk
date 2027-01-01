//! The shell's own "Window" menu and what its items do.

use derisk_bar::{Menu, MenuEntry};

use crate::action::Action;
use derisk_geom::snap::SnapZone;

/// Prefix of item IDs handled by the shell rather than the app.
pub const SHELL_PREFIX: &str = "derisk.";

/// The title of the shell's Window menu.
pub(super) const WINDOW: &str = "Window";

/// The shell's own "Window" menu, appended after every app's menus.
#[must_use]
pub fn window_menu() -> Menu {
    Menu {
        title: WINDOW.into(),
        entries: vec![
            MenuEntry::item("derisk.minimize", "Minimize").with_shortcut("Super+↓"),
            MenuEntry::item("derisk.maximize", "Maximize").with_shortcut("Super+↑"),
            MenuEntry::Submenu {
                label: "Snap".into(),
                entries: vec![
                    MenuEntry::item("derisk.snap.left", "Left Half").with_shortcut("Super+←"),
                    MenuEntry::item("derisk.snap.right", "Right Half").with_shortcut("Super+→"),
                    MenuEntry::item("derisk.snap.top_left", "Top Left").with_shortcut("Super+W Q"),
                    MenuEntry::item("derisk.snap.top_right", "Top Right")
                        .with_shortcut("Super+W E"),
                    MenuEntry::item("derisk.snap.bottom_left", "Bottom Left")
                        .with_shortcut("Super+W Z"),
                    MenuEntry::item("derisk.snap.bottom_right", "Bottom Right")
                        .with_shortcut("Super+W C"),
                ],
            },
            MenuEntry::item("derisk.tile", "Tile").with_shortcut("Super+T"),
            MenuEntry::item("derisk.float", "Float").with_shortcut("Super+F"),
            MenuEntry::item("derisk.promote", "Make Main Window")
                .with_shortcut("Super+Shift+Enter"),
            MenuEntry::item("derisk.keep_on_top", "Keep on Top").with_shortcut("Super+Shift+T"),
            MenuEntry::Separator,
            MenuEntry::item("derisk.overview", "Overview").with_shortcut("Super"),
            MenuEntry::item("derisk.close", "Close").with_shortcut("Alt+F4"),
        ],
    }
}

/// Whether the menu item `id` is the shell's own, and no app's.
#[must_use]
pub fn is_shells(id: &str) -> bool {
    id.starts_with(SHELL_PREFIX)
}

/// Maps a shell menu item ID to the action it performs on `window`.
#[must_use]
pub fn shell_action(item: &str, window: u64) -> Option<Action> {
    let window = Some(window);
    let snap = |zone| Action::Snap { window, zone };
    Some(match item.strip_prefix(SHELL_PREFIX)? {
        "minimize" => Action::Minimize { window },
        "maximize" => Action::ToggleMaximize { window },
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
