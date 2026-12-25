//! Low power mode, drawing on the graphics card, and the power modes.

use derisk_settings::{LowPower, Settings};

#[test]
fn low_power_follows_the_battery_only_when_asked() {
    assert_eq!(Settings::default().power.low_power, LowPower::OnBattery);
    for on_battery in [false, true] {
        assert!(!LowPower::Off.active(on_battery));
        assert!(LowPower::On.active(on_battery));
        assert_eq!(LowPower::OnBattery.active(on_battery), on_battery);
    }
    let (settings, warnings) = Settings::parse("power.low_power = on_battery\n");
    assert!(warnings.is_empty());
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

#[test]
fn power_modes_are_read_from_powerprofilesctl() {
    use derisk_settings::profiles;

    let list = "  performance:\n\
        \x20   CpuDriver:\tintel_pstate\n\
        \x20   Degraded:   no\n\
        \n\
        * balanced:\n\
        \x20   CpuDriver:\tintel_pstate\n\
        \x20   PlatformDriver:\tplatform_profile\n\
        \n\
        \x20 power-saver:\n\
        \x20   CpuDriver:\tintel_pstate\n";
    let (all, active) = profiles::parse_list(list);
    assert_eq!(all, ["performance", "balanced", "power-saver"]);
    assert_eq!(active.as_deref(), Some("balanced"));
    assert_eq!(profiles::parse_list(""), (Vec::new(), None));
    assert_eq!(profiles::label("power-saver"), "Power saver");
    assert_eq!(
        profiles::set_argv("performance"),
        ["powerprofilesctl", "set", "performance"]
    );
}
