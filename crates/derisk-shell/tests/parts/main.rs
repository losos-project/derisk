//! Small parts of the shell, each on its own.

mod clock;
mod snap;

use derisk_actions::tray::{Pixmap, monochrome};
use derisk_geom::geom::rect;
use derisk_motion::{Reveal, StartupAnimation};
use derisk_shell::{
    adaptive::{FormFactor, Habits, Profile},
    overview::{Battery, grid, miniature},
};

/// Checks that `value` is `expected`, but for rounding.
fn assert_near(value: f32, expected: f32) {
    assert!((value - expected).abs() < 1e-6, "{value} is not {expected}");
}

#[test]
fn profiles_adapt_to_the_output() {
    assert_eq!(
        Profile::detect(1280, 800, true).form_factor,
        FormFactor::Tablet
    );
    assert_eq!(
        Profile::detect(2560, 1440, false).form_factor,
        FormFactor::Desktop
    );
    // A small laptop screen without touch gets desktop chrome.
    assert_eq!(
        Profile::detect(1280, 800, false).form_factor,
        FormFactor::Desktop
    );
}

#[test]
fn habits_suggest_apps_used_at_this_time() {
    let mut habits = Habits::default();
    for _ in 0..3 {
        habits.record("mail", 9);
    }
    habits.record("Music", 21);
    habits.record("music", 21);
    assert_eq!(habits.suggestions(9, 1), ["mail"]);
    assert_eq!(habits.suggestions(21, 2), ["music", "mail"]);
}

#[test]
fn a_suggested_app_keeps_the_id_it_is_opened_by() {
    let mut habits = Habits::default();
    habits.record("org.gnome.Loupe.desktop", 9);
    assert_eq!(habits.suggestions(9, 1), ["org.gnome.Loupe.desktop"]);
}

#[test]
fn startup_animation_runs_to_completion() {
    let anim = StartupAnimation {
        reduced_motion: false,
        bar_height: 28.0,
    };
    let start = anim.frame(0);
    assert_eq!(start.reveal, Reveal::Hidden);
    assert_near(start.bar_offset, -28.0);
    assert!(!start.done);
    // The ring has swept round before it blooms open.
    assert!(anim.frame(950).sweep > 0.99);
    assert!(matches!(anim.frame(1200).reveal, Reveal::Iris(_)));
    let end = anim.frame(anim.duration_ms());
    assert!(end.done);
    assert_eq!(end.reveal, Reveal::Shown);
    assert_near(end.open, 1.0);
    assert_near(end.bar_offset, 0.0);
    let reduced = StartupAnimation {
        reduced_motion: true,
        bar_height: 28.0,
    };
    assert!(reduced.duration_ms() < anim.duration_ms());
    assert_eq!(reduced.frame(0).reveal, Reveal::Shown);
    assert_near(reduced.frame(0).cover, 1.0);
}

#[test]
fn tray_icons_become_monochrome() {
    let icon = Pixmap::from_rgba(2, 1, vec![255, 0, 0, 255, 0, 0, 255, 0]).unwrap();
    let mono = monochrome(&icon, [10, 20, 30]);
    assert_eq!(mono.rgba, vec![10, 20, 30, 255, 10, 20, 30, 0]);
    assert!(Pixmap::from_rgba(2, 2, vec![0; 3]).is_none());

    // Fully opaque icons are masked by luminance instead of alpha.
    let opaque = Pixmap::from_rgba(2, 1, vec![255, 255, 255, 255, 0, 0, 0, 255]).unwrap();
    let mono = monochrome(&opaque, [1, 2, 3]);
    assert_ne!(mono.rgba[3], mono.rgba[7]);
    assert!(mono.rgba.chunks(4).all(|p| p[..3] == [1, 2, 3]));
}

#[test]
fn overview_grid_and_battery() {
    let cells: Vec<_> = grid(5, rect(0, 0, 1000, 600), 10).collect();
    assert_eq!(cells.len(), 5);
    for pair in cells.windows(2) {
        assert_ne!(pair[0], pair[1]);
    }
    let dir = std::env::temp_dir().join(format!("derisk-psu-{}", std::process::id()));
    let bat = dir.join("BAT0");
    std::fs::create_dir_all(&bat).unwrap();
    std::fs::write(bat.join("type"), "Battery\n").unwrap();
    std::fs::write(bat.join("capacity"), "77\n").unwrap();
    std::fs::write(bat.join("status"), "Charging\n").unwrap();
    assert_eq!(
        Battery::read(&dir),
        Some(Battery {
            percent: 77,
            charging: true,
            discharging: false,
        })
    );
    std::fs::write(bat.join("status"), "Not charging\n").unwrap();
    let held = Battery::read(&dir).unwrap();
    assert!(!held.charging && !held.discharging);
    std::fs::write(bat.join("status"), "Discharging\n").unwrap();
    assert!(Battery::read(&dir).unwrap().discharging);
    let ac = dir.join("AC");
    std::fs::create_dir_all(&ac).unwrap();
    std::fs::write(ac.join("type"), "Mains\n").unwrap();
    std::fs::write(ac.join("online"), "1\n").unwrap();
    assert!(!Battery::read(&dir).unwrap().discharging);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn workspace_miniatures_keep_windows_where_they_are() {
    // A 1920x1000 work area under a 80 px bar, drawn at a fifth of its size.
    let area = rect(0, 80, 1920, 1000);
    let screen = rect(100, 10, 384, 200);
    // The left half lands on the miniature's left half...
    assert_eq!(
        miniature(rect(0, 80, 960, 1000), area, screen),
        rect(100, 10, 192, 200)
    );
    // ...and a window at the bottom right, at its bottom right.
    assert_eq!(
        miniature(rect(1440, 580, 480, 500), area, screen),
        rect(388, 110, 96, 100)
    );
}
