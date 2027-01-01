//! Several monitors, each with a workspace of its own.

use derisk_geom::snap::SnapZone;
use derisk_shell::shell::{DropTarget, Mode, Monitor, PointerOutcome};

use super::*;

fn monitor(name: &str, x: i32, w: i32, h: i32) -> Monitor {
    Monitor::new(name, rect(x, 0, w, h))
}

/// The main monitor, and a smaller one to the right of it.
fn two() -> Vec<Monitor> {
    vec![
        monitor("DP-1", 0, 1920, 1080),
        monitor("DP-2", 1920, 1280, 1024),
    ]
}

fn desk() -> Shell {
    let mut shell = desktop();
    shell.set_monitors(two(), false);
    shell
}

/// Presses on the other monitor, where there is no window.
fn use_the_other(shell: &mut Shell) {
    let pressed = shell.pointer_down((2500, 500), 0);
    assert_eq!(pressed, Ok(PointerOutcome::Desktop));
}

#[test]
fn each_monitor_shows_a_workspace_of_its_own() {
    let mut shell = desk();
    let bar = shell.profile().top_bar;
    let (a, _) = shell.map_window("editor", "left");
    use_the_other(&mut shell);
    let (b, _) = shell.map_window("editor", "right");
    // Only the main monitor has the bar.
    assert_eq!(frame_of(&shell, a), rect(0, bar, 1920, 1080 - bar));
    assert_eq!(frame_of(&shell, b), rect(1920, 0, 1280, 1024));
    assert_eq!(shell.workspaces().len(), 2);
    assert_eq!((shell.active_workspace(), shell.focused()), (2, Some(b)));
    // What is used last is in front.
    assert_eq!(shell.placements().last().map(|p| p.window), Some(b));
}

#[test]
fn a_workspace_that_shows_is_switched_to_where_it_is() {
    let mut shell = desk();
    let (a, _) = shell.map_window("editor", "left");
    shell
        .run([Action::SwitchWorkspace { workspace: 2 }])
        .into_result()
        .unwrap();
    assert_eq!(shell.monitor_in_use(), rect(1920, 0, 1280, 1024));
    assert_eq!(frame_of(&shell, a).loc.x, 0);
    // One that does not comes up on the monitor in use.
    shell
        .run([Action::SwitchWorkspace { workspace: 3 }])
        .into_result()
        .unwrap();
    assert_eq!(shell.monitor_in_use(), rect(1920, 0, 1280, 1024));
    assert_eq!(frame_of(&shell, a).loc.x, 0);
}

#[test]
fn a_window_is_dragged_to_another_monitor() {
    let mut shell = desk();
    let (a, _) = shell.map_window("editor", "one");
    shell
        .run([Action::Float { window: None }])
        .into_result()
        .unwrap();
    let frame = frame_of(&shell, a);
    let grip = (frame.loc.x + 10, frame.loc.y + 10);
    shell.set_move_modifier(true);
    shell.pointer_down(grip, 0).expect("a window");
    shell.pointer_motion((2300, 300));
    assert_eq!(shell.pointer_up(), Some(DropTarget::Float));
    assert_eq!(frame_of(&shell, a).loc, (2290, 290).into());
    assert_eq!(shell.active_workspace(), 2);
    // At that monitor's edge it snaps to half of that monitor.
    shell.pointer_down((2300, 300), 0).expect("a window");
    shell.pointer_motion((3199, 500));
    let dropped = shell.pointer_up();
    assert!(matches!(
        dropped,
        Some(DropTarget::Snap {
            zone: SnapZone::Right,
            ..
        })
    ));
    let half = frame_of(&shell, a);
    assert!(
        half.loc.x > 2500 && half.loc.x + half.size.w <= 3200,
        "{half:?}"
    );
}

#[test]
fn windows_sent_to_another_monitor_keep_their_place_on_it() {
    let mut shell = desk();
    let (a, _) = shell.map_window("editor", "one");
    shell
        .run([Action::Float { window: None }])
        .into_result()
        .unwrap();
    let before = frame_of(&shell, a);
    let to = Action::MoveToWorkspace {
        window: Some(a.get()),
        workspace: 2,
    };
    shell.run([to]).into_result().unwrap();
    let after = frame_of(&shell, a);
    assert_eq!(after.size, (before.size.w, before.size.h.min(1024)).into());
    assert!(
        after.loc.x >= 1920 && after.loc.x + after.size.w <= 3200,
        "{after:?}"
    );
}

#[test]
fn unplugging_a_monitor_keeps_its_windows_and_plugging_it_in_shows_them() {
    let mut shell = desk();
    let (a, _) = shell.map_window("editor", "left");
    use_the_other(&mut shell);
    let (b, _) = shell.map_window("editor", "right");
    shell
        .run([Action::Float { window: None }])
        .into_result()
        .unwrap();
    let before = frame_of(&shell, b);
    shell.set_monitors(vec![two().remove(0)], false);
    // What was in use comes to the monitor that is left, also when that
    // one changes.
    shell.set_monitors(vec![two().remove(0)], false);
    assert_eq!((shell.active_workspace(), shell.focused()), (2, Some(b)));
    assert!(frame_of(&shell, b).loc.x < 1920);
    shell.set_monitors(two(), false);
    assert_eq!(frame_of(&shell, b), before);
    assert!(matches!(shell.mode(b), Some(Mode::Floating { .. })));
    assert_eq!(shell.active_workspace(), 2);
    // And the other one shows its own again.
    shell
        .run([Action::SwitchWorkspace { workspace: 1 }])
        .into_result()
        .unwrap();
    assert_eq!(shell.monitor_in_use(), rect(0, 0, 1920, 1080));
    assert_eq!(shell.focused(), Some(a));
}

#[test]
fn a_monitor_that_is_not_in_use_goes_without_a_change_to_the_other() {
    let mut shell = desk();
    shell.map_window("editor", "left");
    use_the_other(&mut shell);
    shell.map_window("editor", "right");
    shell
        .run([Action::SwitchWorkspace { workspace: 1 }])
        .into_result()
        .unwrap();
    shell.set_monitors(vec![two().remove(0)], false);
    assert_eq!(shell.active_workspace(), 1);
}

#[test]
fn empty_workspaces_on_a_monitor_stay_open() {
    let mut shell = desk();
    shell.map_window("editor", "left");
    assert_eq!(shell.workspaces().len(), 2);
    shell.set_monitors(vec![two().remove(0)], false);
    assert_eq!(shell.workspaces().len(), 1);
}

#[test]
fn a_desktop_without_windows_is_used_from_the_main_monitor() {
    let (one, other) = (two().remove(0), two().remove(1));
    let mut shell = desktop();
    // The main one is found last, as it can be at sign-in.
    shell.set_monitors(vec![other.clone()], false);
    shell.set_monitors(vec![one.clone(), other.clone()], false);
    assert_eq!(shell.monitor_in_use(), rect(0, 0, 1920, 1080));
    // With a window open, the monitor it is on stays in use.
    shell.map_window("editor", "left");
    shell.set_monitors(vec![other, one], false);
    assert_eq!(shell.monitor_in_use(), rect(0, 0, 1920, 1080));
}
