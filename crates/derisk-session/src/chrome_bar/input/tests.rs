//! The router's three jobs.

use mcsapi_compositor::canvas::Vec2;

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
