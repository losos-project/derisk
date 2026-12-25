//! The on-screen keyboard and the windows that make way for it.

use derisk_actions::action::Action;
use derisk_geom::geom::rect;
use derisk_shell::shell::Shell;

#[test]
fn the_keyboard_floats_over_desktop_windows_and_only_the_focused_one_moves() {
    use derisk_keyboard as keyboard;
    use derisk_shell::shell::KEYBOARD_MAX_WIDTH;
    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    let (a, _) = shell.map_window("files", "Files");
    let (b, _) = shell.map_window("editor", "notes.md");
    shell.apply(Action::Focus { window: b.get() }).unwrap();
    let before = shell.placements();
    assert_eq!(shell.keyboard_area(), None);
    shell.apply(Action::Keyboard { visible: None }).unwrap();
    let area = shell.keyboard_area().unwrap();
    // Capped on a wide screen, centered along the bottom edge.
    assert_eq!(area.size.w, KEYBOARD_MAX_WIDTH);
    assert_eq!(area.size.h, keyboard::HEIGHT);
    assert_eq!(area.loc.x, (1920 - KEYBOARD_MAX_WIDTH) / 2);
    assert_eq!(area.loc.y + area.size.h, 1080);
    let after = shell.placements();
    let frame = |ps: &[derisk_shell::shell::WindowPlacement], w| {
        ps.iter().find(|p| p.window == w).unwrap().frame
    };
    // The unfocused window stays where it was, under the keyboard.
    assert_eq!(frame(&before, a), frame(&after, a));
    // The focused one ends at the keyboard's top edge.
    let focused = frame(&after, b);
    assert_eq!(focused.loc.y, frame(&before, b).loc.y);
    assert_eq!(focused.loc.y + focused.size.h, area.loc.y);
    shell
        .apply(Action::Keyboard {
            visible: Some(false),
        })
        .unwrap();
    assert_eq!(shell.placements(), before);
}

#[test]
fn a_short_window_slides_up_over_the_keyboard_instead_of_shrinking() {
    use derisk_shell::shell::clear_of_keyboard;
    let area = rect(0, 28, 1280, 772);
    let keyboard = rect(160, 552, 960, 248);
    // Too short to lose 150 px: it moves up whole.
    let frame = rect(300, 500, 400, 200);
    assert_eq!(
        clear_of_keyboard(frame, keyboard, area),
        rect(300, 352, 400, 200)
    );
    // Beside the keyboard: untouched.
    let beside = rect(0, 500, 150, 300);
    assert_eq!(clear_of_keyboard(beside, keyboard, area), beside);
    // Taller than the room above the keyboard: pinned to the top and cut.
    let tall = rect(300, 100, 400, 680);
    assert_eq!(
        clear_of_keyboard(tall, keyboard, area),
        rect(300, 100, 400, 452)
    );
}
