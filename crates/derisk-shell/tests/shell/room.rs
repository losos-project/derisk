//! Windows that stay large enough to use, and tiles that show when they
//! are picked.

use derisk_actions::action::{Action, LayoutKind};
use derisk_geom::{geom::rect, snap::SnapZone};
use derisk_shell::shell::{Mode, Shell};
use mcsapi::WindowId;

use super::{desktop, frame_of};

/// The screen the design review used, where the seventh window was
/// 180 pixels wide.
fn laptop() -> Shell {
    Shell::new(rect(0, 0, 1440, 900), false)
}

fn open(shell: &mut Shell, count: usize) -> Vec<WindowId> {
    (0..count)
        .map(|n| shell.map_window("app", &n.to_string()).0)
        .collect()
}

fn floats(shell: &Shell, window: WindowId) -> bool {
    matches!(shell.mode(window), Some(Mode::Floating { .. }))
}

/// The window drawn over all others.
fn front(shell: &Shell) -> Option<WindowId> {
    shell.placements().last().map(|p| p.window)
}

fn maximize(shell: &mut Shell) {
    let window = None;
    shell.apply(Action::ToggleMaximize { window }).unwrap();
}

fn pick(shell: &mut Shell, window: WindowId) {
    let window = window.get();
    shell.apply(Action::Focus { window }).unwrap();
}

#[test]
fn a_window_floats_once_tiles_would_get_too_small() {
    let mut shell = laptop();
    let windows = open(&mut shell, 7);
    let tiled = windows.iter().filter(|w| !floats(&shell, **w)).count();
    assert_eq!(tiled, 3);
    for w in &windows {
        let size = frame_of(&shell, *w).size;
        assert!(size.w >= 390 && size.h >= 290, "{size:?}");
    }
    assert_eq!(front(&shell), windows.last().copied());
    // None opens exactly over another.
    let places: std::collections::BTreeSet<_> = windows
        .iter()
        .map(|w| frame_of(&shell, *w).loc)
        .map(|at| (at.x, at.y))
        .collect();
    assert_eq!(places.len(), windows.len());
}

#[test]
fn a_tile_is_given_again_once_there_is_room() {
    let mut shell = laptop();
    let windows = open(&mut shell, 3);
    shell.apply(Action::Minimize { window: None }).unwrap();
    let next = open(&mut shell, 1)[0];
    assert!(!floats(&shell, next));
    assert!(shell.is_minimized(windows[2]));
}

#[test]
fn a_narrow_screen_gives_each_window_its_whole_width() {
    let mut narrow = Shell::new(rect(0, 0, 390, 780), false);
    let windows = open(&mut narrow, 2);
    assert!(!floats(&narrow, windows[0]), "a lone window has it all");
    assert_eq!(frame_of(&narrow, windows[1]).size.w, 390);
}

#[test]
fn monocle_never_floats() {
    let layout = LayoutKind::Monocle;
    let mut shell = laptop();
    shell.apply(Action::SetLayout { layout }).unwrap();
    for w in open(&mut shell, 7) {
        assert!(!floats(&shell, w));
    }
}

#[test]
fn a_picked_tile_comes_up_over_a_maximized_window() {
    let mut shell = desktop();
    let windows = open(&mut shell, 3);
    maximize(&mut shell);
    assert_eq!(front(&shell), Some(windows[2]));
    pick(&mut shell, windows[0]);
    let order: Vec<_> = shell.placements().iter().map(|p| p.window).collect();
    assert_eq!(order, [windows[2], windows[1], windows[0]]);
    pick(&mut shell, windows[2]);
    assert_eq!(front(&shell), Some(windows[2]));
}

#[test]
fn a_tile_beside_a_snapped_half_stays_under_it() {
    let mut shell = desktop();
    let windows = open(&mut shell, 2);
    let (window, zone) = (None, SnapZone::Left);
    shell.apply(Action::Snap { window, zone }).unwrap();
    pick(&mut shell, windows[0]);
    assert_eq!(front(&shell), Some(windows[1]), "half of the tile shows");
}

#[test]
fn closing_or_minimizing_a_window_leaves_the_maximized_one_in_front() {
    for close in [true, false] {
        let mut shell = desktop();
        let windows = open(&mut shell, 3);
        maximize(&mut shell);
        let monitor = open(&mut shell, 1)[0];
        assert!(floats(&shell, monitor));
        if close {
            shell.unmap_window(monitor).unwrap();
        } else {
            shell.apply(Action::Minimize { window: None }).unwrap();
        }
        assert_eq!(front(&shell), Some(windows[2]));
        assert_eq!(shell.focused(), Some(windows[2]));
    }
}

#[test]
fn a_picked_tile_comes_up_over_windows_that_found_no_room() {
    let mut shell = laptop();
    let windows = open(&mut shell, 4);
    assert!(floats(&shell, windows[3]));
    pick(&mut shell, windows[1]);
    assert_eq!(front(&shell), Some(windows[1]));
    pick(&mut shell, windows[3]);
    assert_eq!(front(&shell), Some(windows[3]));
    // One the person floated stays over the tiles.
    let window = None;
    shell.apply(Action::Float { window }).unwrap();
    pick(&mut shell, windows[1]);
    assert_eq!(front(&shell), Some(windows[3]));
}
