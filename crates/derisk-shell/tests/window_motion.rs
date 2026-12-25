//! How windows open, glide, nudge and grow out of the overview.

use derisk_geom::snap::SnapZone;
use derisk_motion::f;
use derisk_shell::{
    shell::{Mode, WindowPlacement},
    window_motion::{Shown, WindowMotion},
};
use mcsapi::{Geometry, WindowId};

fn id(n: u64) -> WindowId {
    WindowId::new(n).unwrap()
}

fn placed(window: u64, frame: Geometry, mode: Mode) -> WindowPlacement {
    WindowPlacement {
        window: id(window),
        frame,
        client: frame,
        mode,
        focused: false,
    }
}

fn g(x: i32, y: i32, w: i32, h: i32) -> Geometry {
    Geometry::new((x, y).into(), (w, h).into())
}

fn area() -> Geometry {
    g(0, 0, 1000, 600)
}

#[test]
fn nothing_opens_on_the_first_frame() {
    let mut m = WindowMotion::default();
    let p = [placed(1, area(), Mode::Tiled)];
    assert!(m.update(0.0, &p, [id(1)], None, area(), true).is_empty());
}

#[test]
fn an_opening_window_grows_and_fades_in() {
    let mut m = WindowMotion::default();
    m.update(0.0, &[], [], None, area(), true);
    let p = [placed(1, area(), Mode::Tiled)];
    let first = m.update(100.0, &p, [id(1)], None, area(), true)[&id(1)];
    assert_eq!(first.opacity, 0);
    assert_eq!(first.frame, g(30, 18, 940, 564));
    let mid = m.update(100.0 + f64::from(f(11)), &p, [id(1)], None, area(), true)[&id(1)];
    assert!(mid.opacity > 200, "{mid:?}");
    assert!(
        m.update(100.0 + f64::from(f(22)), &p, [id(1)], None, area(), true)
            .is_empty()
    );
}

#[test]
fn one_opened_into_the_right_half_slides_in_from_the_edge() {
    let mut m = WindowMotion::default();
    m.update(0.0, &[], [], None, area(), true);
    let right = g(500, 0, 500, 600);
    let p = [placed(1, right, Mode::Tiled)];
    let first = m.update(0.0, &p, [id(1)], None, area(), true)[&id(1)];
    assert_eq!(
        first,
        Shown {
            frame: g(1040, 0, 500, 600),
            opacity: 255
        }
    );
}

#[test]
fn a_retiled_window_glides_and_a_dragged_one_does_not() {
    let mut m = WindowMotion::default();
    let p = [placed(1, area(), Mode::Tiled)];
    m.update(0.0, &p, [id(1)], None, area(), true);
    let left = [placed(
        1,
        g(0, 0, 500, 600),
        Mode::Snapped {
            zone: SnapZone::Left,
        },
    )];
    let start = m.update(10.0, &left, [id(1)], None, area(), true)[&id(1)];
    assert_eq!(start.frame, area());
    let mid = m.update(10.0 + f64::from(f(12)), &left, [id(1)], None, area(), true)[&id(1)];
    assert!(mid.frame.size.w < 1000 && mid.frame.size.w > 500, "{mid:?}");
    assert!(
        m.update(10.0 + f64::from(f(24)), &left, [id(1)], None, area(), true)
            .is_empty()
    );

    let moved = [placed(
        1,
        g(5, 0, 500, 600),
        Mode::Snapped {
            zone: SnapZone::Left,
        },
    )];
    assert!(
        m.update(500.0, &moved, [id(1)], Some(id(1)), area(), true)
            .is_empty()
    );
}

#[test]
fn a_snap_in_place_nudges_away_from_the_edge() {
    let mut m = WindowMotion::default();
    let right = g(500, 0, 500, 600);
    m.update(
        0.0,
        &[placed(1, right, Mode::Tiled)],
        [id(1)],
        None,
        area(),
        true,
    );
    let snapped = [placed(
        1,
        right,
        Mode::Snapped {
            zone: SnapZone::Right,
        },
    )];
    m.update(10.0, &snapped, [id(1)], None, area(), true);
    let nudged = m.update(
        10.0 + f64::from(f(2)),
        &snapped,
        [id(1)],
        None,
        area(),
        true,
    )[&id(1)];
    assert_eq!(nudged.frame, g(494, 0, 500, 600));
    assert!(
        m.update(10.0 + 1000.0, &snapped, [id(1)], None, area(), true)
            .is_empty()
    );
}

#[test]
fn a_picked_window_grows_out_of_its_card() {
    let mut m = WindowMotion::default();
    let p = [placed(1, area(), Mode::Tiled)];
    m.update(0.0, &p, [id(1)], None, area(), true);
    let card = g(400, 200, 200, 120);
    m.grow(id(1), card, 10.0);
    assert_eq!(
        m.update(10.0, &p, [id(1)], None, area(), true)[&id(1)].frame,
        card
    );
    let mid = m.update(10.0 + f64::from(f(27)), &p, [id(1)], None, area(), true)[&id(1)];
    assert!(mid.frame.size.w > 200 && mid.frame.size.w < 1000, "{mid:?}");
    assert!(
        m.update(10.0 + f64::from(f(54)), &p, [id(1)], None, area(), true)
            .is_empty()
    );
}

#[test]
fn windows_make_room_for_the_keyboard_on_its_curve() {
    let mut m = WindowMotion::default();
    m.update(
        0.0,
        &[placed(1, area(), Mode::Tiled)],
        [id(1)],
        None,
        area(),
        true,
    );
    let short = [placed(1, g(0, 0, 1000, 300), Mode::Tiled)];
    m.keyboard(true);
    m.update(10.0, &short, [id(1)], None, area(), true);
    // A quarter of the way in, expo-out is most of the way there.
    let h = m.update(10.0 + f64::from(f(6)), &short, [id(1)], None, area(), true)[&id(1)]
        .frame
        .size
        .h;
    assert!(h < 360, "{h}");
}

#[test]
fn motion_off_draws_every_window_at_its_frame() {
    let mut m = WindowMotion::default();
    m.update(0.0, &[], [], None, area(), false);
    let p = [placed(1, area(), Mode::Tiled)];
    assert!(m.update(0.0, &p, [id(1)], None, area(), false).is_empty());
}
