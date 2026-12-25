//! The rings and borders around windows.

use derisk_actions::action::Action;
use derisk_geom::geom::rect;
use derisk_shell::shell::Shell;
use derisk_shell_ui::ui::to_rect;
use mcsapi_canvas::{Color32, Pos2, Rect, Shape};

use super::Desk;

/// The accent rings drawn around windows in one frame.
fn focus_rings(shell: &Shell) -> Vec<Rect> {
    let mut desk = Desk::new(shell, false);
    let accent = desk.ui.theme.accent;
    let shapes = desk.frame(shell, 0.0, 5000);
    let rings = shapes.iter().filter_map(|shape| match shape {
        Shape::Frame(f)
            if f.stroke.color == accent && f.stroke.width == derisk_shell_ui::ui::FOCUS_RING =>
        {
            Some(f.rect)
        }
        _ => None,
    });
    rings.collect()
}

#[test]
fn the_focused_window_is_ringed_in_the_accent() {
    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    shell.map_window("files", "Files");
    let (editor, _) = shell.map_window("editor", "Untitled");
    let frame = shell
        .placements()
        .into_iter()
        .find(|p| p.window == editor)
        .unwrap()
        .frame;
    assert_eq!(focus_rings(&shell), vec![to_rect(frame)]);

    // A maximized window meets the screen edges and the top bar: no ring.
    shell
        .apply(Action::ToggleMaximize { window: None })
        .unwrap();
    assert_eq!(focus_rings(&shell).len(), 0);
}

#[test]
fn a_newly_focused_windows_ring_traces_itself_in() {
    let mut shell = Shell::new(rect(0, 0, 1280, 800), false);
    shell.map_window("files", "Files");
    shell.map_window("terminal", "Terminal");
    let mut desk = Desk::new(&shell, false);
    // What was focused from the start is ringed whole.
    let shapes = desk.at(&shell, 1.0);
    assert_eq!(desk.ring_drawn(&shapes), (true, true));

    shell.map_window("editor", "Untitled");
    let shapes = desk.at(&shell, 2.0);
    assert_eq!(desk.ring_drawn(&shapes), (false, false));
    let shapes = desk.at(&shell, 2.2);
    assert_eq!(desk.ring_drawn(&shapes), (false, true));
    // 40 frames.
    let shapes = desk.at(&shell, 2.0 + 41.0 / 60.0);
    assert_eq!(desk.ring_drawn(&shapes), (true, true));
}

#[test]
fn the_dot_the_palette_folds_into_rings_the_window() {
    use derisk_motion::DOT;

    let mut shell = Shell::new(rect(0, 0, 1280, 800), false);
    shell.map_window("files", "Files");
    shell.map_window("editor", "notes.md");
    let mut desk = Desk::new(&shell, false);
    desk.at(&shell, 1.0);
    // The palette began to fold at 4.5 s and has, 16 frames later.
    desk.ui.hold_ring(&shell);
    desk.ui.relay_from(4500.0, Pos2::new(640.0, 300.0));

    // The dot flies to the window while its ring waits for it.
    let accent = desk.ui.theme.accent;
    let dot = |shapes: &[Shape]| {
        shapes.iter().any(
            |s| matches!(s, Shape::Disc { fill, radius, .. } if *fill == accent && *radius == DOT / 2.0),
        )
    };
    let shapes = desk.at(&shell, 5.0);
    assert!(dot(&shapes));
    assert_eq!(desk.ring_drawn(&shapes), (false, false));
    // It lands 90 frames after the fold began, and the ring traces in.
    let landed = 4.5 + 1.5;
    let shapes = desk.at(&shell, landed + 0.1);
    assert!(!dot(&shapes));
    assert_eq!(desk.ring_drawn(&shapes), (false, true));
    let shapes = desk.at(&shell, landed + 0.7);
    assert_eq!(desk.ring_drawn(&shapes), (true, true));
}

/// All that one frame paints, decorations included.
fn painted(shell: &Shell) -> Vec<Shape> {
    let mut desk = Desk::new(shell, true);
    let mut shapes = desk.decorations(shell);
    shapes.extend(desk.frame(shell, 0.0, 5000));
    shapes
}

#[test]
fn a_machines_window_wears_its_label() {
    use derisk_machines::Label;
    use derisk_shell::shell::WindowMachine;

    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    let (files, _) = shell.map_window("files", "Files");
    let (editor, _) = shell.map_window("editor", "notes.md");
    let blue = derisk_shell_ui::icons::machine_colour(Label::Blue);

    shell
        .set_window_machine(
            editor,
            WindowMachine {
                name: "work".into(),
                label: Label::Blue,
            },
        )
        .unwrap();
    let shapes = painted(&shell);
    assert!(shapes.iter().any(|s| matches!(s, Shape::Frame(f)
        if f.stroke.color == blue && f.stroke.width == derisk_shell_ui::ui::FOCUS_RING)));
    // Focus elsewhere, the machine's window keeps a border in its label all
    // the way round.
    shell
        .apply(Action::Focus {
            window: files.get(),
        })
        .unwrap();
    let shapes = painted(&shell);
    assert!(
        shapes.iter().any(|s| matches!(s, Shape::Frame(f)
        if f.stroke.width == derisk_shell_ui::ui::MACHINE_BORDER && f.stroke.color != Color32::TRANSPARENT))
    );
}
