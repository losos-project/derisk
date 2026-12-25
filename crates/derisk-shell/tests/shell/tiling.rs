//! Where windows sit in the work area: tiles, their gaps, maximized and
//! minimized windows.

use derisk_actions::action::Action;
use derisk_geom::snap::SnapZone;
use derisk_shell::shell::{Mode, Shell};
use mcsapi::WindowId;

use super::{desktop, frame_of};

#[test]
fn windows_tile_automatically_inside_the_work_area() {
    let mut shell = desktop();
    let (a, _) = shell.map_window("a", "A");
    let (b, _) = shell.map_window("b", "B");
    let area = shell.work_area();
    let (fa, fb) = (frame_of(&shell, a), frame_of(&shell, b));
    assert!(fa.loc.y >= area.loc.y && fb.loc.y >= area.loc.y);
    assert!(fa.loc.x + fa.size.w <= fb.loc.x, "side by side, no overlap");
    assert_eq!(shell.mode(a), Some(Mode::Tiled));
    assert_eq!(shell.focused(), Some(b));
}

#[test]
fn the_client_has_the_whole_frame() {
    let mut shell = desktop();
    shell.map_window("a", "A");
    shell.map_window("b", "B");
    for p in shell.placements() {
        assert_eq!(p.client, p.frame, "no title bar above the client");
    }
}

#[test]
fn a_lone_or_maximized_window_fills_the_work_area() {
    let mut shell = desktop();
    let (a, _) = shell.map_window("a", "A");
    // Gaps separate tiles; one tile has nothing to be separated from.
    assert_eq!(frame_of(&shell, a), shell.work_area());
    let (b, _) = shell.map_window("b", "B");
    assert_ne!(frame_of(&shell, b), shell.work_area());
    shell
        .apply(Action::ToggleMaximize { window: None })
        .unwrap();
    assert_eq!(frame_of(&shell, b), shell.work_area());
}

#[test]
fn maximize_toggles_and_minimize_hides() {
    let mut shell = desktop();
    let (a, _) = shell.map_window("a", "A");
    shell
        .apply(Action::ToggleMaximize { window: None })
        .unwrap();
    assert_eq!(
        shell.mode(a),
        Some(Mode::Snapped {
            zone: SnapZone::Maximize
        })
    );
    shell
        .apply(Action::ToggleMaximize { window: None })
        .unwrap();
    assert_ne!(
        shell.mode(a),
        Some(Mode::Snapped {
            zone: SnapZone::Maximize
        })
    );
    shell.apply(Action::Minimize { window: None }).unwrap();
    assert!(shell.is_minimized(a));
    assert!(shell.placements().iter().all(|p| p.window != a));
    shell.apply(Action::Restore { window: a.get() }).unwrap();
    assert!(!shell.is_minimized(a));
}

/// The space between two side-by-side tiles, and between each and the
/// work area's left and right edges.
fn gaps_around(shell: &Shell, a: WindowId, b: WindowId) -> (i32, i32, i32) {
    let area = shell.work_area();
    let (fa, fb) = (frame_of(shell, a), frame_of(shell, b));
    (
        fa.loc.x - area.loc.x,
        fb.loc.x - (fa.loc.x + fa.size.w),
        area.loc.x + area.size.w - (fb.loc.x + fb.size.w),
    )
}

#[test]
fn tiles_are_five_pixels_apart_by_default() {
    let mut shell = desktop();
    let (a, _) = shell.map_window("a", "A");
    let (b, _) = shell.map_window("b", "B");
    assert_eq!(gaps_around(&shell, a, b), (5, 5, 5));
    let area = shell.work_area();
    assert_eq!(frame_of(&shell, a).loc.y - area.loc.y, 5);
}

#[test]
fn the_gap_setting_moves_tiles_and_snapped_halves() {
    let mut shell = desktop();
    let (a, _) = shell.map_window("a", "A");
    let (b, _) = shell.map_window("b", "B");
    for gaps in [0, 7, 16] {
        shell.set_gaps(gaps);
        let g = i32::from(gaps);
        assert_eq!(gaps_around(&shell, a, b), (g, g, g), "gap {gaps}");
    }

    let area = shell.work_area();
    let left = SnapZone::Left.geometry(area, 7);
    let right = SnapZone::Right.geometry(area, 7);
    assert_eq!(left.loc.x - area.loc.x, 7);
    assert_eq!(right.loc.x - (left.loc.x + left.size.w), 7);
    assert_eq!(area.loc.x + area.size.w - (right.loc.x + right.size.w), 7);
}

#[test]
fn every_workspace_reports_where_its_windows_sit() {
    let mut shell = desktop();
    let (a, _) = shell.map_window("files", "Files");
    let (b, _) = shell.map_window("editor", "Untitled");
    let first = shell.workspaces()[0];
    let tiled = shell.placements();
    // A second workspace with one window, then back to the first.
    shell
        .apply(Action::SwitchWorkspace { workspace: 2 })
        .unwrap();
    let (c, _) = shell.map_window("terminal", "sh");
    let second = shell.workspaces()[1];
    shell
        .apply(Action::SwitchWorkspace { workspace: 1 })
        .unwrap();

    // The active workspace: its placements, focus and all.
    assert_eq!(shell.placements_on(first), shell.placements());
    let windows: Vec<_> = shell
        .placements_on(first)
        .iter()
        .map(|p| p.window)
        .collect();
    assert_eq!(windows, [a, b]);
    // Another one: laid out the same way, with nothing focused.
    let others = shell.placements_on(second);
    assert_eq!(others.len(), 1);
    assert_eq!(others[0].window, c);
    assert!(!others[0].focused);
    assert_eq!(others[0].frame, shell.work_area());
    assert_eq!(tiled.len(), 2);
}
