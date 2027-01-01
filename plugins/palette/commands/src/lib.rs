//! Commands: what the shell itself can do with no window in mind, such as
//! the overview, the on-screen keyboard, cycling focus, the layouts, the
//! shortcut list, a screenshot and the tour of the desktop.

use derisk_palette_sdk::t;
use derisk_palette_sdk::{Category, Entry, Guest, Hook, Manifest, Value, View, export, json};

struct Commands;

impl Guest for Commands {
    fn describe() -> Manifest {
        Manifest::new(
            "commands",
            "The shell's own commands: overview, keyboard, focus, layouts",
        )
        .hooks(&[Hook::Entries])
        .categories(&[Category::Command])
        .actions(&[
            "overview",
            "keyboard",
            "focus_next",
            "focus_previous",
            "set_layout",
            "shortcut_help",
            "show_desktop",
            "screenshot",
            "tutorial",
        ])
    }

    fn entries(_: View) -> Vec<Entry> {
        entries()
    }

    fn query(_: View, _: String) -> Vec<Entry> {
        Vec::new()
    }
}

/// The catalog, which needs nothing from the view.
#[must_use]
pub fn entries() -> Vec<Entry> {
    let commands: [(String, &str, Value, Option<&str>, &str); 10] = [
        (
            t!("Overview"),
            "view-app-grid",
            json!({"action": "overview"}),
            Some("Super"),
            "expose desktop show all",
        ),
        (
            t!("On-Screen Keyboard"),
            "input-keyboard",
            json!({"action": "keyboard"}),
            None,
            "osk virtual touch type keys show hide",
        ),
        (
            t!("Next Window"),
            "go-next",
            json!({"action": "focus_next"}),
            Some("Alt+Tab"),
            "focus switch cycle",
        ),
        (
            t!("Previous Window"),
            "go-previous",
            json!({"action": "focus_previous"}),
            Some("Alt+Shift+Tab"),
            "focus switch cycle back",
        ),
        (
            t!("Tall Layout"),
            "view-dual",
            json!({"action": "set_layout", "layout": "tall"}),
            Some("Super+Shift+M"),
            "tiling main stack",
        ),
        (
            t!("Monocle Layout"),
            "view-fullscreen",
            json!({"action": "set_layout", "layout": "monocle"}),
            Some("Super+M"),
            "tiling fullscreen one at a time",
        ),
        (
            t!("Keyboard Shortcuts"),
            "preferences-desktop-keyboard-shortcuts",
            json!({"action": "shortcut_help", "visible": true}),
            Some("Super+/"),
            "keys keybindings hotkeys help list",
        ),
        (
            t!("Show Desktop"),
            "user-desktop",
            json!({"action": "show_desktop"}),
            Some("Super+D"),
            "minimize all hide windows wallpaper",
        ),
        (
            t!("Take a Screenshot"),
            "applets-screenshooter",
            json!({"action": "screenshot"}),
            Some("Print"),
            "screen capture picture print",
        ),
        (
            t!("Take the Tour"),
            "help-browser",
            json!({"action": "tutorial", "visible": true}),
            None,
            "tutorial welcome help introduction getting started guide",
        ),
    ];
    commands
        .into_iter()
        .map(|(title, icon, action, shortcut, keywords)| {
            Entry::new(Category::Command, icon, title, &[action])
                .detail(t!("Desktop"))
                .keywords(keywords)
                .shortcut(shortcut)
        })
        .collect()
}

export!(Commands with_types_in derisk_palette_sdk::bindings);
