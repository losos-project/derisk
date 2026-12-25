//! Windows moved with the pointer.

use derisk_actions::action::Action;
use derisk_geom::snap::SnapZone;
use derisk_shell::shell::{DropTarget, Mode, PointerOutcome};

use super::{desktop, frame_of};

#[test]
fn super_dragging_a_window_to_the_left_edge_snaps_and_offers_snap_assist() {
    let mut shell = desktop();
    let (a, _) = shell.map_window("a", "A");
    let (b, _) = shell.map_window("b", "B");
    let f = frame_of(&shell, b);
    let grab = (f.loc.x + f.size.w / 2, f.loc.y + f.size.h / 2);
    shell.set_move_modifier(true);
    assert!(matches!(
        shell.pointer_down(grab, 0).unwrap(),
        PointerOutcome::Handled { .. }
    ));
    shell.pointer_motion((grab.0 - 50, grab.1));
    assert!(matches!(
        shell.pointer_motion((1, 500)),
        Some(DropTarget::Snap {
            zone: SnapZone::Left,
            ..
        })
    ));
    shell.pointer_up();
    assert_eq!(
        shell.mode(b),
        Some(Mode::Snapped {
            zone: SnapZone::Left
        })
    );
    let assist = shell.snap_assist().expect("snap assist");
    assert_eq!(assist.zone, SnapZone::Right);
    assert!(assist.candidates.contains(&a));
}

#[test]
fn dragging_a_snapped_window_away_restores_a_floating_frame() {
    let mut shell = desktop();
    let (a, _) = shell.map_window("a", "A");
    shell
        .apply(Action::Snap {
            window: None,
            zone: SnapZone::Left,
        })
        .unwrap();
    // From its title in the top bar: above the window, and off to the
    // side of a window snapped left.
    shell.grab_title((1500, 10));
    shell.pointer_motion((900, 500));
    shell.pointer_up();
    let Some(Mode::Floating { frame }) = shell.mode(a) else {
        panic!("floats");
    };
    // It hangs below the pointer, centred on it.
    let frame: mcsapi::Geometry = frame.into();
    assert!(frame.loc.y > 500);
    assert_eq!(frame.loc.x + frame.size.w / 2, 900);
}

#[test]
fn dragging_a_floating_window_by_its_title_keeps_its_offset() {
    let mut shell = desktop();
    let (a, _) = shell.map_window("a", "A");
    shell.apply(Action::Float { window: None }).unwrap();
    let before = frame_of(&shell, a);
    shell.grab_title((100, 10));
    shell.pointer_motion((160, 50));
    shell.pointer_up();
    let after = frame_of(&shell, a);
    assert_eq!(
        (after.loc.x - before.loc.x, after.loc.y - before.loc.y),
        (60, 40)
    );
}

#[test]
fn a_dragged_window_stays_below_the_top_bar() {
    let mut shell = desktop();
    let (a, _) = shell.map_window("a", "A");
    shell.apply(Action::Float { window: None }).unwrap();
    let f = frame_of(&shell, a);
    let inside = (f.loc.x + 20, f.loc.y + f.size.h / 2);
    shell.set_move_modifier(true);
    shell.pointer_down(inside, 0).unwrap();
    shell.pointer_motion((inside.0, 0));
    shell.pointer_up();
    assert_eq!(frame_of(&shell, a).loc.y, shell.work_area().loc.y);
}

#[test]
fn small_drags_and_client_clicks_do_not_move_windows() {
    let mut shell = desktop();
    let (a, _) = shell.map_window("a", "A");
    let f = frame_of(&shell, a);
    let inside = (f.loc.x + 100, f.loc.y + 200);
    assert!(matches!(
        shell.pointer_down(inside, 0).unwrap(),
        PointerOutcome::Client { window, .. } if window == a
    ));
    shell.pointer_up();
    shell.set_move_modifier(true);
    shell.pointer_down(inside, 1000).unwrap();
    shell.pointer_motion((inside.0 + 2, inside.1 + 2));
    shell.pointer_up();
    assert_eq!(shell.mode(a), Some(Mode::Tiled));
    // Letting go of Super gives clicks back to the window.
    shell.set_move_modifier(false);
    assert!(matches!(
        shell.pointer_down(inside, 2000).unwrap(),
        PointerOutcome::Client { .. }
    ));
}
