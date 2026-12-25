//! Blur, low power, and the screen dimming and shutting.

use derisk_actions::action::Action;
use derisk_geom::geom::rect;
use derisk_motion::StartupFrame;
use derisk_settings_model::LowPower;
use derisk_shell::shell::Shell;
use derisk_shell_ui::ui::{ShellUi, to_rect};
use mcsapi_canvas::{Pos2, Shape, Vec2};

use super::Desk;

#[test]
fn translucent_panels_report_blur_areas_unless_low_power() {
    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    shell.map_window("editor", "notes.md");
    shell
        .apply(Action::Overview {
            visible: Some(true),
        })
        .unwrap();
    let mut desk = Desk::new(&shell, true);
    desk.frame(&shell, 0.0, 5000);
    let bar = shell.profile().top_bar;
    let areas = desk.blurred();
    assert!(areas.contains(&rect(0, 0, 1920, bar)), "{areas:?}");
    assert!(desk.ui.blur_regions().iter().all(|b| b.strength > 0));

    shell.effects.low_power = LowPower::On;
    desk.frame(&shell, 0.0, 5100);
    assert!(desk.ui.blur_regions().is_empty());

    shell.effects.low_power = LowPower::Off;
    shell.effects.blur = 0;
    desk.frame(&shell, 0.0, 5200);
    assert!(desk.ui.blur_regions().is_empty());
}

#[test]
fn opaque_panels_are_not_blurred() {
    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    shell
        .apply(Action::Overview {
            visible: Some(true),
        })
        .unwrap();
    shell.effects.panels.top_bar = 100;
    let mut desk = Desk::new(&shell, true);
    desk.frame(&shell, 0.0, 5000);
    let bar = shell.profile().top_bar;
    let areas = desk.blurred();
    assert!(!areas.contains(&rect(0, 0, 1920, bar)), "{areas:?}");
}

#[test]
fn low_power_skips_the_startup_animation() {
    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    shell.effects.low_power = LowPower::On;
    let ui = ShellUi::new(&shell, false);
    assert_eq!(ui.startup_frame(0), StartupFrame::DONE);
    shell.effects.low_power = LowPower::Off;
    shell.effects.reduce_motion = true;
    let ui = ShellUi::new(&shell, true);
    assert!(!ui.startup_frame(0).done);
}

#[test]
fn the_screen_shuts_into_a_line() {
    let shell = Shell::new(rect(0, 0, 1280, 800), false);
    let mut desk = Desk::new(&shell, false);
    desk.at(&shell, 1.0);
    desk.ui.shut_down();
    desk.at(&shell, 1.1);
    assert!(!desk.ui.has_shut());
    // 10 frames' wait, then 16 to narrow.
    let shapes = desk.at(&shell, 1.1 + 27.0 / 60.0);
    assert!(desk.ui.has_shut());
    let accent = desk.ui.theme.accent;
    let line = shapes
        .iter()
        .find_map(|s| match s {
            Shape::Rect(r) if r.fill == accent => Some(r.rect),
            _ => None,
        })
        .expect("the line");
    assert_eq!(line.size(), Vec2::new(300.0, 4.0));
    assert_eq!(line.center(), Pos2::new(640.0, 400.0));

    desk.ui.open_up();
    let shapes = desk.at(&shell, 2.0);
    assert!(
        !shapes
            .iter()
            .any(|s| matches!(s, Shape::Rect(r) if r.fill == accent && r.rect.height() == 4.0))
    );
}

#[test]
fn an_idle_screen_dims_over_a_second_and_comes_back() {
    let mut shell = Shell::new(rect(0, 0, 1280, 800), false);
    let mut desk = Desk::new(&shell, false);
    let dark = |shapes: &[Shape]| match shapes.last() {
        Some(Shape::Rect(r)) if r.rect == to_rect(rect(0, 0, 1280, 800)) => r.fill.a(),
        _ => 0,
    };
    assert_eq!(dark(&desk.at(&shell, 1.0)), 0);
    shell.dimmed = true;
    desk.at(&shell, 2.0);
    let half = dark(&desk.at(&shell, 2.5));
    assert!((80..100).contains(&half), "{half}");
    assert_eq!(dark(&desk.at(&shell, 3.1)), 170);
    shell.dimmed = false;
    desk.at(&shell, 4.0);
    assert_eq!(dark(&desk.at(&shell, 5.1)), 0);
}
