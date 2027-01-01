//! The app that edits the settings file.

use derisk_settings::{Page, SettingsApp};
use derisk_settings_model::{Settings, choice::Policy};

use super::temp_dir;

#[test]
fn app_tracks_unsaved_changes() {
    let dir = temp_dir("app");
    let path = dir.join("settings.conf");
    let mut app = SettingsApp::open(Some(path.clone()));
    assert!(!app.is_dirty());
    app.settings.notifications.sounds = false;
    assert!(app.is_dirty());
    app.revert();
    assert!(app.settings.notifications.sounds);
    app.settings.desktop.gaps = 4;
    app.save();
    assert!(!app.is_dirty());
    assert_eq!(app.status(), Some("Saved"));
    assert_eq!(Settings::load(&path).unwrap().0.desktop.gaps, 4);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn app_reports_invalid_files() {
    let dir = temp_dir("invalid");
    let path = dir.join("settings.conf");
    std::fs::write(&path, "desktop.gaps = lots\n").unwrap();
    let app = SettingsApp::open(Some(path));
    assert!(app.status().unwrap().contains("line 1"));
    assert!(app.error().unwrap().is_warning());
    assert!(app.error().unwrap().doc().is_some());
    let mut memory_only = SettingsApp::open(None);
    memory_only.settings.desktop.gaps = 2;
    memory_only.save();
    assert!(memory_only.is_dirty());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn default_apps_is_listed_only_when_the_policy_says() {
    let app = SettingsApp::open(None);
    assert!(app.listed(Page::Privacy));
    let hidden = app.with_policy(Policy::default());
    assert!(!hidden.listed(Page::DefaultApps));
    let shown = hidden.with_policy(Policy {
        browser: false,
        search: true,
    });
    assert!(shown.listed(Page::DefaultApps));
}

#[test]
fn every_page_has_an_icon_of_its_own() {
    let mut icons = Page::ALL.map(Page::icon).to_vec();
    for icon in &icons {
        assert_ne!(
            derisk_icons::glyph(icon),
            "•",
            "no glyph stands in for {icon}"
        );
    }
    icons.sort_unstable();
    icons.dedup();
    assert_eq!(icons.len(), Page::ALL.len());
}
