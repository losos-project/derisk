//! The router's three jobs.

use mcsapi_compositor::smithay_gpui::Button;

use super::*;

fn placed(id: u64, x: f32, y: f32, w: f32, h: f32, grab: bool) -> Placed {
    Placed {
        window: WindowId(id),
        rect: Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, h)),
        grab,
    }
}

fn at(x: f32, y: f32) -> Pointer {
    Pointer {
        at: Some(Pos2::new(x, y)),
        ..Pointer::default()
    }
}

#[test]
fn motion_is_local_to_the_window_under_the_pointer() {
    let windows = [
        placed(1, 0.0, 0.0, 800.0, 32.0, false),
        placed(2, 100.0, 34.0, 160.0, 90.0, true),
    ];
    let mut router = Router::default();
    let out = router.route(&windows, &at(110.0, 40.0));
    assert_eq!(
        out,
        [Tell::Input(WindowId(2), Input::Motion { x: 10.0, y: 6.0 })]
    );
    let out = router.route(&windows, &at(50.0, 10.0));
    assert_eq!(out[0], Tell::Input(WindowId(2), Router::AWAY));
    assert_eq!(out[1], Tell::Input(WindowId(2), Input::Left));
    assert_eq!(
        out[2],
        Tell::Input(WindowId(1), Input::Motion { x: 50.0, y: 10.0 })
    );
}

#[test]
fn a_press_on_a_picture_painted_elsewhere_is_told_where_it_is_in_it() {
    let card = placed(1, 0.0, 0.0, 360.0, 112.0, false);
    let mut pointer = at(942.0, 124.0);
    pointer.down = pointer.at;
    pointer.pressed.push(Button::Left);
    let out = Router::default().route(&[card], &pointer.shifted(Vec2::new(908.0, 36.0)));
    let pressed = Input::Button {
        button: Button::Left,
        pressed: true,
    };
    assert_eq!(
        out,
        [
            Tell::Input(WindowId(1), Input::Motion { x: 34.0, y: 88.0 }),
            Tell::Input(WindowId(1), pressed),
        ]
    );
}

#[test]
fn a_pointer_that_rests_is_told_once_until_its_window_moves() {
    let mut router = Router::default();
    let bar = placed(1, 0.0, 0.0, 800.0, 32.0, false);
    assert_eq!(router.route(&[bar], &at(50.0, 10.0)).len(), 1);
    assert_eq!(router.route(&[bar], &at(50.0, 10.0)), []);
    let lower = placed(1, 0.0, 4.0, 800.0, 32.0, false);
    assert_eq!(
        router.route(&[lower], &at(50.0, 10.0)),
        [Tell::Input(WindowId(1), Input::Motion { x: 50.0, y: 6.0 })]
    );
    // Off the window and back onto the same place.
    router.route(&[lower], &at(50.0, 300.0));
    assert_eq!(router.route(&[lower], &at(50.0, 10.0)).len(), 1);
}

#[test]
fn a_press_outside_closes_the_menu_and_its_release_is_not_a_click() {
    let windows = [
        placed(1, 0.0, 0.0, 800.0, 32.0, false),
        placed(2, 100.0, 34.0, 160.0, 90.0, true),
    ];
    let mut router = Router::default();
    let mut press = at(500.0, 300.0);
    press.pressed.push(Button::Left);
    assert_eq!(router.route(&windows, &press)[0], Tell::Close(WindowId(2)));
    let mut release = at(500.0, 300.0);
    release.released.push(Button::Left);
    assert_eq!(router.route(&windows, &release).len(), 0);
}

#[test]
fn a_drag_that_starts_on_the_bar_follows_the_pointer_off_it() {
    let windows = [placed(1, 0.0, 0.0, 800.0, 32.0, false)];
    let mut router = Router::default();
    let mut press = at(400.0, 10.0);
    press.pressed.push(Button::Left);
    router.route(&windows, &press);
    assert!(router.owns(&windows, Pos2::new(400.0, 300.0)));
    let out = router.route(&windows, &at(400.0, 300.0));
    assert_eq!(
        out,
        [Tell::Input(
            WindowId(1),
            Input::Motion { x: 400.0, y: 300.0 }
        )]
    );
    let mut release = at(400.0, 300.0);
    release.released.push(Button::Left);
    let out = router.route(&windows, &release);
    assert_eq!(
        out.last(),
        Some(&Tell::Input(
            WindowId(1),
            Input::Button {
                button: Button::Left,
                pressed: false
            }
        ))
    );
    assert!(!router.owns(&windows, Pos2::new(400.0, 300.0)));
}

#[test]
fn a_press_that_moved_on_within_the_frame_is_told_where_it_was_made() {
    let windows = [placed(1, 0.0, 0.0, 800.0, 32.0, false)];
    let mut pointer = at(400.0, 28.0);
    pointer.down = Some(Pos2::new(400.0, 10.0));
    pointer.pressed.push(Button::Left);
    let motion = |y| Tell::Input(WindowId(1), Input::Motion { x: 400.0, y });
    let button = Input::Button {
        button: Button::Left,
        pressed: true,
    };
    assert_eq!(
        Router::default().route(&windows, &pointer),
        [motion(10.0), Tell::Input(WindowId(1), button), motion(28.0)]
    );
}

#[test]
fn a_window_that_grows_under_the_pointer_forgets_what_was_hovered() {
    let mut router = Router::default();
    router.route(&[placed(1, 0.0, 90.0, 400.0, 10.0, false)], &at(5.0, 95.0));
    let grown = placed(1, 0.0, 50.0, 400.0, 50.0, false);
    let out = router.route(&[grown], &at(5.0, 95.0));
    assert_eq!(out[0], Tell::Input(WindowId(1), Router::AWAY));
    let motion = Input::Motion { x: 5.0, y: 45.0 };
    assert_eq!(out.last(), Some(&Tell::Input(WindowId(1), motion)));
}

#[test]
fn a_press_on_the_bar_closes_the_menu_instead_of_clicking() {
    let windows = [
        placed(1, 0.0, 0.0, 800.0, 32.0, false),
        placed(2, 100.0, 34.0, 160.0, 90.0, true),
    ];
    let mut router = Router::default();
    let mut press = at(110.0, 10.0);
    press.pressed.push(Button::Left);
    let out = router.route(&windows, &press);
    assert!(out.contains(&Tell::Close(WindowId(2))));
    assert!(
        !out.iter()
            .any(|tell| matches!(tell, Tell::Input(_, Input::Button { .. })))
    );
}

#[test]
fn an_open_menu_takes_the_whole_screen_for_its_dismissal() {
    let bar = placed(1, 0.0, 0.0, 800.0, 32.0, false);
    let menu = placed(2, 100.0, 34.0, 160.0, 90.0, true);
    let router = Router::default();
    assert!(!router.owns(&[bar], Pos2::new(500.0, 300.0)));
    assert!(router.owns(&[bar, menu], Pos2::new(500.0, 300.0)));
}

#[test]
fn what_comes_over_the_desktop_closes_menus_and_not_the_bar() {
    let bar = placed(1, 0.0, 0.0, 800.0, 32.0, false);
    let menu = placed(2, 100.0, 34.0, 160.0, 90.0, true);
    let told: Vec<_> = Router::fold(&[bar, menu]).collect();
    assert_eq!(told, [Tell::Close(WindowId(2))]);
}
