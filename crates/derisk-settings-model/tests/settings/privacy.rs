//! What apps may reach, what is remembered, and the privacy display.

use derisk_settings_model::Settings;

#[test]
fn privacy_settings_round_trip() {
    let mut settings = Settings::default();
    settings.privacy.devices.location = false;
    settings.privacy.devices.camera = false;
    settings.privacy.remember_recent = false;
    settings.privacy.empty_trash_days = 7;
    let text = settings.to_text();
    assert!(text.contains("privacy.empty_trash_days = 7\n"), "{text}");
    let (parsed, warnings) = Settings::parse(&text);
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(parsed, settings);
    let (_, warnings) = Settings::parse("privacy.empty_trash_days = 400\n");
    assert_eq!(warnings.len(), 1);
}

#[test]
fn screenshots_are_redacted_unless_switched_off() {
    assert!(Settings::default().privacy.redact_screenshots);
    let (settings, warnings) = Settings::parse("privacy.redact_screenshots = false\n");
    assert!(warnings.is_empty(), "{warnings:?}");
    assert!(!settings.privacy.redact_screenshots);
}

#[test]
fn the_privacy_display_is_off_until_turned_on() {
    let defaults = Settings::default().privacy_display;
    assert!(!defaults.enabled);
    assert!(defaults.when.passwords && defaults.when.notifications && !defaults.maximum);
    assert_eq!(defaults.apps.len(), 0);
    let mut settings = Settings::default();
    assert!(settings.set("privacy_display.apps", "a.desktop, b"));
    assert_eq!(settings.privacy_display.apps, ["a.desktop", "b"]);
    assert!(settings.set("privacy_display.apps", ""));
    assert_eq!(settings.privacy_display.apps.len(), 0);
    assert!(!settings.set("privacy_display.apps", "ok,../bad/path"));
}
