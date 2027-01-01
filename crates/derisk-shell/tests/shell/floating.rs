//! Windows that float over the others, dialogs among them, and which one
//! has the focus.

use derisk_actions::action::Action;
use derisk_geom::snap::SnapZone;
use derisk_shell::shell::{Mode, PointerOutcome};

use super::{desktop, frame_of};

#[test]
fn a_dialog_floats_centred_on_its_parent() {
    let mut shell = desktop();
    // The parent is in the stack beside the first window, where a third
    // tile would have halved it.
    let (_first, _) = shell.map_window("other", "Other");
    let (main, _) = shell.map_window("app", "Main");
    let (dialog, _) = shell.map_window("app", "Save as");
    shell.set_parent(dialog, Some(main)).unwrap();
    let (p, d) = (frame_of(&shell, main), frame_of(&shell, dialog));
    assert!(matches!(shell.mode(dialog), Some(Mode::Floating { .. })));
    // Twice the centre, so odd sizes compare exactly, give or take the
    // pixel halving loses.
    let centre = |g: mcsapi::Geometry| (2 * g.loc.x + g.size.w, 2 * g.loc.y + g.size.h);
    let ((dx, dy), (px, py)) = (centre(d), centre(p));
    assert!(
        (dx - px).abs() <= 1 && (dy - py).abs() <= 1,
        "centred on the parent"
    );
    assert!(d.size.w < p.size.w && d.size.h < p.size.h);
}

#[test]
fn a_modal_dialog_of_no_window_floats_in_the_middle() {
    let mut shell = desktop();
    let (app, _) = shell.map_window("app", "Main");
    let tile = frame_of(&shell, app);
    let (picker, _) = shell.map_window("files", "Open a file");
    shell.set_modal(picker, true).unwrap();
    assert!(matches!(shell.mode(picker), Some(Mode::Floating { .. })));
    assert_eq!(shell.focused(), Some(picker));
    assert_eq!(frame_of(&shell, app), tile, "the app keeps its place");
    let (area, frame) = (shell.work_area(), frame_of(&shell, picker));
    let middle = |g: mcsapi::Geometry| (2 * g.loc.x + g.size.w, 2 * g.loc.y + g.size.h);
    let ((ax, ay), (fx, fy)) = (middle(area), middle(frame));
    assert!((ax - fx).abs() <= 1 && (ay - fy).abs() <= 1);
    // One the person put in a place stays there.
    shell.set_modal(picker, false).unwrap();
    let (window, zone) = (None, SnapZone::Maximize);
    shell.apply(Action::Snap { window, zone }).unwrap();
    shell.set_modal(picker, true).unwrap();
    assert!(!matches!(shell.mode(picker), Some(Mode::Floating { .. })));
}

#[test]
fn a_floating_window_takes_the_size_it_draws_at() {
    let mut shell = desktop();
    let (_first, _) = shell.map_window("other", "Other");
    let (calculator, _) = shell.map_window("macos.com.apple.calculator", "Calculator");
    shell
        .apply(Action::Float {
            window: Some(calculator.get()),
        })
        .unwrap();
    let before = frame_of(&shell, calculator);
    shell.fit_floating(calculator, (230, 408)).unwrap();
    let after = frame_of(&shell, calculator);
    assert_eq!((after.size.w, after.size.h), (230, 408));
    let centre = |g: mcsapi::Geometry| (2 * g.loc.x + g.size.w, 2 * g.loc.y + g.size.h);
    let ((ax, ay), (bx, by)) = (centre(after), centre(before));
    assert!((ax - bx).abs() <= 1 && (ay - by).abs() <= 1, "same centre");

    // Larger than the work area, it is kept inside it.
    let area = shell.work_area();
    shell.fit_floating(calculator, (5000, 5000)).unwrap();
    let big = frame_of(&shell, calculator);
    assert_eq!((big.loc, big.size), (area.loc, area.size));

    // A tiled window keeps its tile.
    let (tiled, _) = shell.map_window("app", "Tiled");
    let tile = frame_of(&shell, tiled);
    shell.fit_floating(tiled, (100, 100)).unwrap();
    assert_eq!(frame_of(&shell, tiled), tile);
}

#[test]
fn a_modal_dialog_keeps_its_parents_input() {
    let mut shell = desktop();
    let (main, _) = shell.map_window("app", "Main");
    let (other, _) = shell.map_window("other", "Other");
    let (dialog, _) = shell.map_window("app", "Delete?");
    shell.set_parent(dialog, Some(main)).unwrap();
    shell.set_modal(dialog, true).unwrap();
    shell.apply(Action::Focus { window: main.get() }).unwrap();
    assert_eq!(
        shell.focused(),
        Some(dialog),
        "focusing the parent focuses the dialog"
    );
    shell
        .apply(Action::Focus {
            window: other.get(),
        })
        .unwrap();
    // A click in the parent's client area brings the dialog back and does
    // not reach the parent.
    let p = frame_of(&shell, main);
    let corner = (p.loc.x + 5, p.loc.y + p.size.h - 5);
    assert_eq!(
        shell.pointer_down(corner, 0).unwrap(),
        PointerOutcome::Handled { effects: vec![] }
    );
    assert_eq!(shell.focused(), Some(dialog));
    // Closed, it leaves the parent free.
    shell.unmap_window(dialog).unwrap();
    shell.apply(Action::Focus { window: main.get() }).unwrap();
    assert_eq!(shell.focused(), Some(main));
}

#[test]
fn attention_lasts_until_the_window_is_focused() {
    let mut shell = desktop();
    let (a, _) = shell.map_window("a", "A");
    let (b, _) = shell.map_window("b", "B");
    shell.set_attention(b, true).unwrap();
    assert_eq!(shell.wanting_attention().count(), 0, "b is focused already");
    shell.set_attention(a, true).unwrap();
    assert_eq!(shell.wanting_attention().collect::<Vec<_>>(), vec![a]);
    let ws = shell.workspace_of(a).unwrap();
    assert!(shell.workspace_wants_attention(ws));
    shell.apply(Action::Focus { window: a.get() }).unwrap();
    assert_eq!(shell.wanting_attention().count(), 0);
    assert!(!shell.workspace_wants_attention(ws));
}

#[test]
fn a_window_opened_over_snapped_halves_floats_on_top() {
    let mut shell = desktop();
    shell.map_window("org.derisk.files", "Files");
    shell
        .apply(Action::Snap {
            window: None,
            zone: SnapZone::Left,
        })
        .unwrap();
    shell.map_window("org.derisk.editor", "Text Editor");
    shell
        .apply(Action::Snap {
            window: None,
            zone: SnapZone::Right,
        })
        .unwrap();
    let (settings, _) = shell.map_window("org.derisk.settings", "Settings");

    assert!(matches!(shell.mode(settings), Some(Mode::Floating { .. })));
    // Placements are drawn bottom to top: the new window is last, over both
    // halves, at a usable size rather than the gap between them.
    let placements = shell.placements();
    assert_eq!(placements.last().map(|p| p.window), Some(settings));
    let frame = frame_of(&shell, settings);
    let area = shell.work_area();
    assert!(frame.size.w >= area.size.w / 2 && frame.size.h >= area.size.h / 2);
}
