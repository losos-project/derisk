//! Low power mode, and drawing on the graphics card.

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
fn the_processor_draws_unless_the_graphics_card_is_asked_for() {
    assert!(!Settings::default().power.gpu_rendering);
    let (settings, warnings) = Settings::parse("power.gpu_rendering = true\n");
    assert!(warnings.is_empty(), "{warnings:?}");
    assert!(settings.power.gpu_rendering);
    assert!(settings.to_text().contains("power.gpu_rendering = true\n"));
}
