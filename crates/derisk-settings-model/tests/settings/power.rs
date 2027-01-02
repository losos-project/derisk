//! Low power mode, and settings that are gone.

use derisk_settings_model::{LowPower, Settings};

#[test]
fn low_power_follows_the_battery_only_when_asked() {
    assert_eq!(Settings::default().power.low_power, LowPower::OnBattery);
    for on_battery in [false, true] {
        assert!(!LowPower::Off.active(on_battery));
        assert!(LowPower::On.active(on_battery));
        assert_eq!(LowPower::OnBattery.active(on_battery), on_battery);
    }
    let (settings, warnings) = Settings::parse("power.low_power = on_battery\n");
    assert_eq!(warnings.len(), 0);
    assert_eq!(settings.power.low_power, LowPower::OnBattery);
}

#[test]
fn apps_once_kept_off_the_graphics_card_are_forgotten_without_a_warning() {
    let (settings, warnings) = Settings::parse(
        "graphics.off = org.derisk.files,steam
",
    );
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(settings, Settings::default());
    assert!(!settings.to_text().contains("graphics"));
}

#[test]
fn the_whole_desktops_old_setting_is_dropped_without_a_warning() {
    let (settings, warnings) = Settings::parse("power.gpu_rendering = true\n");
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(settings, Settings::default());
    assert!(!settings.to_text().contains("gpu_rendering"));
}
