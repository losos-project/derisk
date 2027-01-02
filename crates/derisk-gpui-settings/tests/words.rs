//! No page of Settings shows a word twice.

use derisk_branding::Branding;
use derisk_gpui_kit::reading::{Screen, Sealed};
use derisk_gpui_settings::SettingsWindow;
use derisk_settings::Page;
use derisk_system_settings::computer::Computer;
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
        _ => &[],
    }
}

/// What the computer and its system are called, which is different wherever
/// this runs.
fn called() -> Vec<String> {
    let (system, computer) = (Branding::system(), Computer::this());
    let said = [
        system.own_name(),
        system.version(),
        system.build(),
        computer.model(),
        computer.processor(),
        computer.firmware(),
        computer.kernel(),
    ];
    let parts = computer.graphics().iter().chain(computer.disks());
    let said = said.into_iter().flatten().chain(parts.map(String::as_str));
    said.flat_map(|name| name.split(|letter: char| !letter.is_alphanumeric()))
        .map(str::to_owned)
        .collect()
}

/// What `page` shows twice, with all it shows.
fn twice(page: Page) -> Option<String> {
    let action = page.action();
    let build = |window: &mut gpui::Window, cx: &mut gpui::App| {
        cx.new(|cx| SettingsWindow::new(Some(action), window, cx))
    };
    let mut screen = Screen::open(1000.0, build).unwrap();
    let called = if page == Page::About {
        called()
    } else {
        Vec::new()
    };
    let mut names: Vec<&str> = called.iter().map(String::as_str).collect();
    names.extend(named(page));
    let twice = screen.words("Settings").unwrap().twice(&names);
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
