//! The System page's choice of updates, with stand-ins for LosOS's programs.

use std::{fs, os::unix::fs::PermissionsExt as _, path::Path};

use derisk_gpui_kit::reading::{Screen, Sealed};
use derisk_gpui_settings::SettingsWindow;
use derisk_settings::Page;
use gpui::AppContext as _;

/// Puts a program `name` that does `script` where the page looks for it.
fn program(home: &Path, name: &str, script: &str) {
    let path = home.join(name);
    fs::write(&path, format!("#!/bin/sh\n{script}\n")).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn shown(screen: &mut Screen<SettingsWindow>) -> Vec<String> {
    let mut lines = screen.lines().unwrap();
    lines.retain(|line| ["Nightly", "Weekly", "Monthly", "Yearly"].contains(&line.as_str()));
    lines
}

#[test]
fn only_faster_updates_are_offered_and_asked_about() {
    Sealed::run("only_faster_updates_are_offered_and_asked_about", |home| {
        fs::write(home.join("channel"), "monthly\n").unwrap();
        let read = r#"read -r channel <"$HOME/channel"; echo "$channel""#;
        program(home, "losos-update-channel", read);
        let start = r#"echo "$*" >"$HOME/asked"; echo weekly >"$HOME/channel""#;
        program(home, "losos-system", start);
        let asked = || fs::read_to_string(home.join("asked")).ok();

        let mut screen = Screen::open(1000.0, |window, cx| {
            cx.new(|cx| SettingsWindow::new(Some(Page::System.action()), window, cx))
        })
        .unwrap();
        assert_eq!(shown(&mut screen), ["Nightly", "Weekly", "Monthly"]);

        assert!(screen.press("Monthly").unwrap());
        assert!(!screen.press("Cancel").unwrap(), "it follows that one");

        assert!(screen.press("Weekly").unwrap());
        assert!(screen.press("Cancel").unwrap(), "{:#?}", screen.lines());
        assert_eq!(asked(), None);

        assert!(screen.press("Weekly").unwrap());
        assert!(screen.press("Switch").unwrap());
        assert_eq!(shown(&mut screen), ["Nightly", "Weekly"]);
        let unit = "start losos-update-channel@weekly.service\n";
        assert_eq!(asked().as_deref(), Some(unit));
    });
}
