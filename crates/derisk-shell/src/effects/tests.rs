//! What each preference and the battery do to the look, and the settings watch.

use super::*;

const PLUGGED: Option<Battery> = Some(Battery {
    percent: 50,
    charging: true,
    discharging: false,
});
const UNPLUGGED: Option<Battery> = Some(Battery {
    percent: 50,
    charging: false,
    discharging: true,
});
/// Plugged in but held below full charge ("Not charging").
const HELD: Option<Battery> = Some(Battery {
    percent: 80,
    charging: false,
    discharging: false,
});

/// Checks that `value` is `expected`, but for rounding.
fn assert_near(value: f32, expected: f32) {
    assert!((value - expected).abs() < 1e-6, "{value} is not {expected}");
}

#[test]
fn default_look_is_translucent_blurred_and_animated() {
    let look = Effects::default().resolve(None);
    assert!(!look.low_power);
    assert!(look.blur > 0);
    assert!(look.top_bar < 1.0 && look.top_bar >= 0.2);
    assert!(look.animate && look.shadows);
    assert_eq!(look.min_fps, None);
    assert_eq!(look.vrr, None);
}

#[test]
fn low_power_drops_blur_shadows_animation_and_frames() {
    let effects = Effects {
        low_power: LowPower::On,
        ..Effects::default()
    };
    let look = effects.resolve(PLUGGED);
    assert!(look.low_power);
    assert_eq!(look.blur, 0);
    assert!(!look.animate && !look.shadows);
    assert_eq!(look.min_fps, Some(LOW_POWER_MIN_FPS));
    assert!(look.top_bar >= LOW_POWER_MIN_OPACITY);
}

#[test]
fn on_battery_mode_needs_a_discharging_battery() {
    let effects = Effects {
        low_power: LowPower::OnBattery,
        ..Effects::default()
    };
    assert!(!effects.resolve(None).low_power);
    assert!(!effects.resolve(PLUGGED).low_power);
    assert!(!effects.resolve(HELD).low_power);
    assert!(effects.resolve(UNPLUGGED).low_power);
    let off = Effects {
        low_power: LowPower::Off,
        ..effects
    };
    assert!(!off.resolve(UNPLUGGED).low_power);
}

#[test]
fn opacity_follows_settings_within_bounds() {
    let effects = Effects {
        panels: PanelOpacity {
            top_bar: 100,
            overview: 35,
            snap_assist: 5,
        },
        ..Effects::default()
    };
    let look = effects.resolve(None);
    assert_near(look.top_bar, 1.0);
    assert_near(look.overview, 0.35);
    assert_near(look.snap_assist, 0.2);
}

#[test]
fn shadows_follow_the_window_style() {
    let mut effects = Effects::default();
    assert!(effects.resolve(None).shadows);
    effects.windows.shadows = false;
    assert!(!effects.resolve(None).shadows);
}

#[test]
fn reduce_motion_stops_animation_but_keeps_blur() {
    let effects = Effects {
        reduce_motion: true,
        ..Effects::default()
    };
    let look = effects.resolve(None);
    assert!(!look.animate);
    assert!(look.blur > 0);
}

#[test]
fn vrr_choice_overrides_detection_only_when_set() {
    for (vrr, expected) in [
        (Vrr::Automatic, None),
        (Vrr::On, Some(true)),
        (Vrr::Off, Some(false)),
    ] {
        let effects = Effects {
            vrr,
            ..Effects::default()
        };
        assert_eq!(effects.resolve(None).vrr, expected);
    }
}

#[test]
fn watch_reloads_when_the_file_changes() {
    let dir = std::env::temp_dir().join(format!("derisk-effects-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.conf");
    let mut watch = SettingsWatch::new(Some(path.clone()));
    assert_eq!(watch.poll(), Some(Settings::default()));
    assert_eq!(watch.poll(), None);

    std::fs::write(&path, "appearance.blur = 2\npower.low_power = on\n").unwrap();
    let effects = Effects::from_settings(&watch.poll().expect("file appeared"));
    assert_eq!(effects.blur, 2);
    assert_eq!(effects.low_power, LowPower::On);
    assert_eq!(watch.poll(), None);

    std::fs::remove_file(&path).unwrap();
    assert_eq!(watch.poll(), Some(Settings::default()));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn watch_without_a_path_yields_defaults_once() {
    let mut watch = SettingsWatch::new(None);
    assert_eq!(watch.poll(), Some(Settings::default()));
    assert_eq!(watch.poll(), None);
}
