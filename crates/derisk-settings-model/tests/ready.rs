//! Whether apps are opened ahead of time.

use derisk_settings_model::Settings;

#[test]
fn apps_are_kept_ready_until_someone_says_otherwise() {
    assert!(Settings::default().desktop.ready_apps);
    let (settings, warnings) = Settings::parse("desktop.ready_apps = false\n");
    assert_eq!(warnings.len(), 0);
    assert!(!settings.desktop.ready_apps);
    assert!(settings.to_text().contains("desktop.ready_apps = false\n"));
}
