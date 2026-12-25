//! Values that ease, things that glide, and outlines that trace themselves.

use derisk_motion::ease;
use derisk_shell_ui::motion::{appear, glide, outline, set_enabled, set_speed, tween};
use mcsapi_canvas::{Canvas, Id, Input, Pos2, Rect, Vec2};

/// Checks that `value` is `expected`, but for rounding.
fn assert_near(value: f32, expected: f32) {
    assert!((value - expected).abs() < 1e-6, "{value} is not {expected}");
}

fn frame(canvas: &Canvas, time: f64, run: impl FnOnce(&Canvas)) {
    let input = Input {
        time,
        ..Input::default()
    };
    canvas.run(input, run);
}

#[test]
fn a_tween_eases_from_where_it_was() {
    let canvas = Canvas::default();
    let id = Id::new("t");
    let mut v = 0.0;
    frame(&canvas, 0.0, |c| {
        v = tween(c, id, 10.0, 100.0, ease::SMOOTH);
    });
    assert_near(v, 10.0);
    frame(&canvas, 1.0, |c| {
        v = tween(c, id, 20.0, 100.0, ease::SMOOTH);
    });
    assert_near(v, 10.0);
    frame(&canvas, 1.05, |c| {
        v = tween(c, id, 20.0, 100.0, ease::SMOOTH);
    });
    assert!((v - 15.0).abs() < 0.1);
    frame(&canvas, 1.2, |c| {
        v = tween(c, id, 20.0, 100.0, ease::SMOOTH);
    });
    assert_near(v, 20.0);
}

#[test]
fn motion_off_jumps_to_the_end() {
    let canvas = Canvas::default();
    let id = Id::new("t");
    let mut v = 0.0;
    frame(&canvas, 0.0, |c| {
        set_enabled(c, false);
        v = tween(c, id, 1.0, 100.0, ease::OUT);
    });
    frame(&canvas, 0.01, |c| v = tween(c, id, 5.0, 100.0, ease::OUT));
    assert_near(v, 5.0);
    frame(&canvas, 0.02, |c| {
        v = appear(c, Id::new("a"), 0.0, 100.0, ease::OUT);
    });
    assert_near(v, 1.0);
}

#[test]
fn a_quicker_desktop_finishes_sooner() {
    let canvas = Canvas::default();
    let id = Id::new("t");
    let mut v = 0.0;
    frame(&canvas, 0.0, |c| {
        set_speed(c, 4.0);
        v = tween(c, id, 0.0, 100.0, ease::SMOOTH);
    });
    frame(&canvas, 1.0, |c| v = tween(c, id, 1.0, 100.0, ease::SMOOTH));
    assert_near(v, 0.0);
    // A quarter of the film's 100 ms.
    frame(&canvas, 1.026, |c| {
        v = tween(c, id, 1.0, 100.0, ease::SMOOTH);
    });
    assert_near(v, 1.0);
}

#[test]
fn a_moved_thing_glides_and_a_new_one_does_not() {
    let canvas = Canvas::default();
    let id = Id::new("g");
    let mut off = Vec2::ZERO;
    frame(&canvas, 0.0, |c| {
        off = glide(c, id, Pos2::new(0.0, 0.0), 100.0, ease::OUT);
    });
    assert_eq!(off, Vec2::ZERO);
    frame(&canvas, 0.01, |c| {
        off = glide(c, id, Pos2::new(0.0, 50.0), 100.0, ease::OUT);
    });
    assert_eq!(off, Vec2::new(0.0, -50.0));
    frame(&canvas, 0.2, |c| {
        off = glide(c, id, Pos2::new(0.0, 50.0), 100.0, ease::OUT);
    });
    assert_eq!(off, Vec2::ZERO);
}

#[test]
fn the_outline_runs_clockwise_from_the_top_left() {
    let r = Rect::from_min_size(Pos2::new(0.0, 0.0), Vec2::new(100.0, 50.0));
    let full = outline(r, 10.0, 1.0);
    assert_eq!(full[0], Pos2::new(10.0, 0.0));
    let half = outline(r, 10.0, 0.25);
    // A quarter of the way round is along the top or down the right.
    let end = *half.last().unwrap();
    assert!(end.x > 50.0);
}
