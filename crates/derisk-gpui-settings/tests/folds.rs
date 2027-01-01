//! What can be done with a setting is folded until it is asked for.

use derisk_gpui_kit::reading::{Screen, Sealed};
use derisk_gpui_settings::SettingsWindow;
use derisk_settings::Page;
use gpui::AppContext as _;

#[test]
fn a_press_on_the_line_shows_its_actions_and_another_hides_them() {
    Sealed::run(
        "a_press_on_the_line_shows_its_actions_and_another_hides_them",
        |home| {
            let folder = home.join(".config/derisk");
            std::fs::create_dir_all(&folder).unwrap();
            let changed = "shortcut.edition = 2\nshortcut.palette = Super+P\n";
            std::fs::write(folder.join("settings.conf"), changed).unwrap();
            let action = Page::Shortcuts.action();
            let mut screen = Screen::open(1000.0, |window, cx| {
                cx.new(|cx| SettingsWindow::new(Some(action), window, cx))
            })
            .unwrap();
            let reset = |screen: &mut Screen<SettingsWindow>| {
                let lines = screen.lines().unwrap();
                lines.iter().any(|line| line == "Reset")
            };
            assert!(!reset(&mut screen));
            assert!(screen.press("Changed by you").unwrap());
            assert!(reset(&mut screen));
            assert!(screen.press("Changed by you").unwrap());
            assert!(!reset(&mut screen));
        },
    );
}
