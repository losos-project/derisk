//! No page of Settings shows a word twice.

use derisk_gpui_kit::reading::{Screen, Sealed};
use derisk_gpui_settings::SettingsWindow;
use derisk_settings::Page;
use gpui::AppContext as _;

/// What `page` shows that has its name from elsewhere: places, keys, apps, and
/// commands that are called the same in every menu.
fn named(page: Page) -> &'static [&'static str] {
    match page {
        Page::TopBar => &["Top"],
        Page::Shortcuts => &[
            "Top", "Bottom", "Left", "Right", "Half", "Super", "Shift", "Enter", "Files",
            "Settings", "System", "Monitor", "Desktop", "Power", "User",
        ],
        Page::Graphics => &["Settings", "System", "Monitor"],
        _ => &[],
    }
}

/// What `page` shows twice, with all it shows.
fn twice(page: Page) -> Option<String> {
    let action = page.action();
    let build = |window: &mut gpui::Window, cx: &mut gpui::App| {
        cx.new(|cx| SettingsWindow::new(Some(action), window, cx))
    };
    let mut screen = Screen::open(1000.0, build).unwrap();
    let twice = screen.words("Settings").unwrap().twice(named(page));
    let lines = screen.lines().unwrap();
    (!twice.is_empty()).then(|| format!("{action} shows twice:\n{twice}in {lines:#?}\n"))
}

#[test]
fn no_word_is_twice_on_a_page() {
    Sealed::run("no_word_is_twice_on_a_page", |_| {
        let twice: String = Page::ALL.into_iter().filter_map(twice).collect();
        assert!(twice.is_empty(), "{twice}");
    });
}
