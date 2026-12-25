//! The settings file, and the app that edits it.

use std::path::PathBuf;

use derisk_settings::{
    Accent, ColorScheme, Layout, LowPower, Profile, Settings, SettingsApp, Vrr,
    choice::SearchEngine,
};

use super::temp_dir;

#[test]
fn text_round_trips_every_field() {
    let mut settings = Settings::default();
    settings.appearance.scheme = ColorScheme::Light;
    settings.appearance.accent = Accent::Rose;
    settings.appearance.text_scale = 1.25;
    settings.appearance.reduce_motion = true;
    settings.desktop.layout = Layout::Monocle;
    settings.desktop.gaps = 0;
    settings.desktop.workspaces = 4;
    settings.desktop.profile = Profile::Tablet;
    settings.desktop.vrr = Vrr::Off;
    settings.input.natural_scroll = false;
    settings.input.repeat_delay_ms = 250;
    settings.input.repeat_rate = 40;
    settings.notifications.do_not_disturb = true;
    settings.power.suspend_after_min = 0;
    settings.appearance.blur = 0;
    settings.appearance.panels.top_bar = 100;
    settings.appearance.panels.overview = 35;
    settings.appearance.panels.snap_assist = 20;
    settings.power.low_power = LowPower::On;
    settings.power.gpu_rendering = true;
    settings.privacy.usage_ping = false;
    settings.privacy.redact_screenshots = false;
    settings.privacy_display.enabled = true;
    settings.privacy_display.notifications = false;
    settings.privacy_display.maximum = true;
    settings.privacy_display.apps = vec!["org.derisk.files".into(), "org.mozilla.firefox".into()];
    settings.defaults.browser = "org.mozilla.firefox.desktop".into();
    settings.defaults.search = Some(SearchEngine::Ecosia);
    let (parsed, warnings) = Settings::parse(&settings.to_text());
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(parsed, settings);
}

#[test]
fn invalid_lines_warn_and_keep_defaults() {
    let text = "\
        # comment\n\
        desktop.workspaces = 12\n\
        desktop.gaps = 16 # trailing comment\n\
        appearance.accent = plaid\n\
        no equals sign\n\
        unknown.key = 1\n\
        input.tap_to_click = false\n";
    let (settings, warnings) = Settings::parse(text);
    assert_eq!(settings.desktop.workspaces, 9);
    assert_eq!(settings.desktop.gaps, 16);
    assert_eq!(settings.appearance.accent, Accent::Teal);
    assert!(!settings.input.tap_to_click);
    let lines: Vec<usize> = warnings.iter().map(|w| w.line).collect();
    assert_eq!(lines, [2, 4, 5, 6]);
}

#[test]
fn set_rejects_out_of_range_values() {
    let mut settings = Settings::default();
    assert!(!settings.set("appearance.text_scale", "3"));
    assert!(!settings.set("input.repeat_rate", "0"));
    assert!(!settings.set("power.dim_after_min", "-1"));
    assert!(!settings.set("appearance.blur", "11"));
    assert!(!settings.set("appearance.top_bar_opacity", "10"));
    assert!(!settings.set("power.low_power", "sometimes"));
    assert!(!settings.set("desktop.vrr", "maybe"));
    assert_eq!(settings, Settings::default());
    assert!(settings.set("power.dim_after_min", "0"));
    assert_eq!(settings.power.dim_after_min, 0);
}

#[test]
fn save_and_load_through_a_file() {
    let dir = temp_dir("file");
    let path = dir.join("nested/settings.conf");
    assert_eq!(
        Settings::load(&path).unwrap(),
        (Settings::default(), vec![])
    );
    let mut settings = Settings::default();
    settings.desktop.layout = Layout::Monocle;
    settings.save(&path).unwrap();
    assert_eq!(Settings::load(&path).unwrap().0, settings);
    assert!(!dir.join("nested/settings.conf.tmp").exists());
    std::fs::remove_dir_all(dir).unwrap();
}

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
fn customization_round_trips() {
    use derisk_settings::{BarPosition, Fit, Keys, Rgb, Shortcut, WallpaperKind};
    let mut settings = Settings::default();
    settings.top_bar.position = BarPosition::Bottom;
    settings.top_bar.autohide = true;
    settings.top_bar.search = false;
    settings.top_bar.clock_24h = false;
    settings.windows.corner_radius = 0;
    settings.windows.shadows = false;
    settings.wallpaper.kind = WallpaperKind::Video;
    // `#` inside a path or a color is not a comment.
    settings.wallpaper.path = PathBuf::from("/home/me/Videos/loop #2.webm");
    settings.wallpaper.fit = Fit::Fit;
    settings.wallpaper.color = Rgb(0x12, 0xab, 0xef);
    settings.wallpaper.interval_min = 5;
    settings.wallpaper.pause_in_low_power = false;
    settings.wallpaper.lock_screen = PathBuf::from("/home/me/Pictures/lake.jpg");
    settings
        .shortcuts
        .set(Shortcut::Palette, Keys::parse("Ctrl+Alt+P"));
    settings
        .shortcuts
        .set(Shortcut::SnapLeft, Keys::parse("Ctrl+K Left"));
    settings.shortcuts.set(Shortcut::Close, None);
    let text = settings.to_text();
    assert!(text.contains("wallpaper.color = #12abef\n"), "{text}");
    assert!(text.contains("shortcut.palette = Ctrl+Alt+P\n"), "{text}");
    assert!(text.contains("shortcut.close = none\n"), "{text}");
    assert!(
        text.contains("shortcut.snap_left = Ctrl+K Left\n"),
        "{text}"
    );
    let (parsed, warnings) = Settings::parse(&text);
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(parsed, settings);
}
