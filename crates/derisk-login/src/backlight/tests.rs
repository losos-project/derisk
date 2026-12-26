use std::{path::PathBuf, time::Instant};

use super::*;

fn class(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("derisk-backlight-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn device(class: &Path, name: &str, kind: &str, max: u32, level: u32) -> PathBuf {
    let dir = class.join(name);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("type"), format!("{kind}\n")).unwrap();
    std::fs::write(dir.join("max_brightness"), format!("{max}\n")).unwrap();
    std::fs::write(dir.join("brightness"), format!("{level}\n")).unwrap();
    dir
}

#[test]
fn the_firmware_backlight_wins() {
    let dir = class("rank");
    device(&dir, "intel_backlight", "raw", 96000, 50000);
    device(&dir, "acpi_video0", "firmware", 100, 80);
    let found = find(&dir).unwrap();
    assert_eq!((found.name.as_str(), found.max), ("acpi_video0", 100));
    assert_eq!(found.brightness(), Some(80));
    assert!(find(&class("none")).is_none());
}

#[test]
fn dimming_goes_down_never_up_and_never_off() {
    assert_eq!(dim_level(100, 100), 15);
    assert_eq!(dim_level(10, 100), 10);
    assert_eq!(dim_level(255, 3), 1);
    assert_eq!(dim_level(0, 100), 0);
}

#[test]
fn typing_dims_and_an_empty_field_restores_after_a_while() {
    let dir = class("dim");
    let panel = device(&dir, "panel", "raw", 1000, 800);
    let mut dim = PasswordDim::new(find(&dir));
    let t0 = Instant::now();
    let shown = Field {
        shown: true,
        ..Field::default()
    };
    let typed = Field {
        typed: true,
        ..shown
    };
    // A prompt alone, before anything is typed, leaves the screen be.
    assert_eq!(dim.update(shown, t0), None);
    assert_eq!(dim.update(typed, t0), Some(("panel".into(), 150)));
    std::fs::write(panel.join("brightness"), "150").unwrap();
    assert_eq!(dim.update(typed, t0), None);
    // Checking what was typed keeps it dim; a wrong answer empties the
    // field, which stays dim for a while in case of another try.
    let checking = Field {
        checking: true,
        ..shown
    };
    assert_eq!(dim.update(checking, t0), None);
    assert_eq!(dim.update(shown, t0 + Duration::from_secs(1)), None);
    assert!(dim.is_dimmed());
    assert_eq!(
        dim.update(shown, t0 + Duration::from_secs(1) + HOLD),
        Some(("panel".into(), 800))
    );
    assert!(!dim.is_dimmed());
}

#[test]
fn the_prompt_going_restores_at_once_unless_the_keys_moved_it() {
    let dir = class("gone");
    let panel = device(&dir, "panel", "raw", 100, 60);
    let mut dim = PasswordDim::new(find(&dir));
    let t0 = Instant::now();
    let typed = Field {
        shown: true,
        typed: true,
        checking: false,
    };
    assert_eq!(dim.update(typed, t0), Some(("panel".into(), 15)));
    std::fs::write(panel.join("brightness"), "15").unwrap();
    assert_eq!(dim.update(Field::default(), t0), Some(("panel".into(), 60)));
    std::fs::write(panel.join("brightness"), "60").unwrap();
    // Dimmed again, then the brightness keys turned it up: it stays.
    assert!(dim.update(typed, t0).is_some());
    std::fs::write(panel.join("brightness"), "40").unwrap();
    assert_eq!(dim.update(Field::default(), t0), None);
}

#[test]
fn without_a_backlight_nothing_happens() {
    let mut dim = PasswordDim::new(None);
    let typed = Field {
        shown: true,
        typed: true,
        checking: false,
    };
    assert_eq!(dim.update(typed, Instant::now()), None);
    assert!(!dim.is_dimmed());
}

#[test]
fn logind_sets_it_on_the_callers_session() {
    let argv = set_brightness_argv("panel", 15);
    assert_eq!(argv[4], "/org/freedesktop/login1/session/auto");
    assert_eq!(
        &argv[6..],
        ["SetBrightness", "ssu", "backlight", "panel", "15"]
    );
    assert_eq!(
        &set_kind_argv("leds", "tpacpi::kbd_backlight", 1)[6..],
        ["SetBrightness", "ssu", "leds", "tpacpi::kbd_backlight", "1"]
    );
}
