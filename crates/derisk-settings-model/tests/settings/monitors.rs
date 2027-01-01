//! What is kept about the monitors.

use derisk_settings_model::{MonitorPrefs, MonitorUse, Monitors, ScreenMode, Settings};

/// A laptop whose screen is off, and the monitor it is plugged into.
fn desk() -> Monitors {
    let dell = MonitorPrefs::new("DEL DELL U2720Q =7")
        .showing(Some(ScreenMode::new((3840, 2160), 59_997)))
        .placed(Some((-1920, 40)))
        .used_as(MonitorUse::Main);
    let mut monitors = Monitors::default();
    monitors.put(dell);
    monitors.put(MonitorPrefs::new("eDP-1").used_as(MonitorUse::Off));
    monitors
}

#[test]
fn every_monitor_has_a_line() {
    let settings = Settings {
        monitors: desk(),
        ..Settings::default()
    };
    let text = settings.to_text();
    for line in [
        "monitors.mirror = false\n",
        "monitors.monitor = 3840x2160@59.997 -1920,40 main DEL DELL U2720Q =7\n",
        "monitors.monitor = - - off eDP-1\n",
    ] {
        assert!(text.contains(line), "{text}");
    }
    let (parsed, warnings) = Settings::parse(&text);
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(parsed.monitors, desk());
}

#[test]
fn a_monitor_is_remembered_once() {
    let mut monitors = desk();
    let moved = MonitorPrefs::new("eDP-1").placed(Some((0, 0)));
    monitors.put(moved.clone());
    assert_eq!(monitors.known().len(), 2);
    assert_eq!(monitors.get("eDP-1"), moved);
}

#[test]
fn lines_that_make_no_sense_are_ignored() {
    for bad in [
        "",
        "eDP-1",
        "1920x1080 0,0 main eDP-1",
        "0x1080@60.000 0,0 main eDP-1",
        "- 0 main eDP-1",
        "- - sideways eDP-1",
        "- - on ",
    ] {
        let (settings, warnings) = Settings::parse(&format!("monitors.monitor = {bad}\n"));
        assert_eq!(warnings.len(), 1, "{bad}");
        assert_eq!(settings.monitors, Monitors::default());
    }
}

#[test]
fn a_name_fits_in_a_line() {
    assert_eq!(Monitors::name(" ACM\tA # 1\n"), "ACM A 1");
}

#[test]
fn the_old_profile_is_no_error() {
    assert_eq!(Settings::parse("desktop.profile = tablet\n").1, []);
}
