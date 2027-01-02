//! The About page's button for updates, with a stand-in for the bus.

use std::{fs, os::unix::fs::PermissionsExt as _, path::Path};

use derisk_gpui_kit::reading::{Screen, Sealed};
use derisk_gpui_settings::SettingsWindow;
use derisk_settings::Page;
use gpui::AppContext as _;

fn about() -> Screen<SettingsWindow> {
    Screen::open(1000.0, |window, cx| {
        cx.new(|cx| SettingsWindow::new(Some(Page::About.action()), window, cx))
    })
    .unwrap()
}

/// Answers as systemd-sysupdated does, with what is in the files of `home`.
fn sysupdated(home: &Path) {
    let script = r#"#!/bin/sh
for method; do :; done
case $method in
  ListTargets) echo '{"type":"a(sso)","data":[[["host","host","/host"]]]}' ;;
  *)
    [ -e "$HOME/$method" ] || { echo "Call failed: no network" >&2; exit 1; }
    read -r version <"$HOME/$method"
    echo "{\"type\":\"s\",\"data\":[\"$version\"]}" ;;
esac
"#;
    let path = home.join("busctl");
    fs::write(&path, script).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn updates_are_looked_for_only_where_sysupdate_makes_them() {
    Sealed::run(
        "updates_are_looked_for_only_where_sysupdate_makes_them",
        |home| {
            assert!(!about().press("Check updates").unwrap());

            sysupdated(home);
            let mut screen = about();
            let mut answer = |newer: &str, installed: &str| {
                fs::write(home.join("CheckNew"), format!("{newer}\n")).unwrap();
                fs::write(home.join("GetVersion"), format!("{installed}\n")).unwrap();
                assert!(screen.press("Check updates").unwrap());
                screen.lines().unwrap()
            };
            let says = |lines: &[String], text: &str| {
                assert!(lines.iter().any(|line| line == text), "{text}: {lines:#?}");
            };
            says(&answer("99.1", "98"), "99.1 is available.");
            says(&answer("", ""), "Up to date");
            let waits = answer("", "99.1");
            let system = derisk_branding::Branding::system();
            if system.build().is_some() {
                says(&waits, "99.1 is installed. Restart to use it.");
            }
            fs::remove_file(home.join("CheckNew")).unwrap();
            assert!(screen.press("Check updates").unwrap());
            let lines = screen.lines().unwrap();
            let why = "Could not check for updates: Call failed: no network";
            assert!(lines.iter().any(|line| line.contains(why)), "{lines:#?}");
        },
    );
}
