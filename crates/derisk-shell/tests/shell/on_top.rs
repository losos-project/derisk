//! Windows kept above the focused one.

use derisk_actions::action::Action;
use mcsapi::WindowId;

use super::{desktop, frame_of};

#[test]
fn a_window_kept_on_top_stays_above_the_focused_one() {
    let mut shell = desktop();
    let (pinned, _) = shell.map_window("clock", "Clock");
    shell.apply(Action::Float { window: None }).unwrap();
    shell
        .apply(Action::KeepOnTop {
            window: None,
            on: None,
        })
        .unwrap();
    assert!(shell.is_on_top(pinned));
    let (other, _) = shell.map_window("editor", "notes.md");
    shell.apply(Action::Float { window: None }).unwrap();
    assert_eq!(shell.focused(), Some(other));
    let order: Vec<WindowId> = shell.placements().iter().map(|p| p.window).collect();
    assert_eq!(order.last(), Some(&pinned), "{order:?}");
    // Where both are, a press reaches the one on top.
    let f = frame_of(&shell, pinned);
    let inside = (f.loc.x + f.size.w / 2, f.loc.y + f.size.h / 2);
    assert_eq!(shell.window_at(inside).map(|p| p.window), Some(pinned));

    // Flipped again, it is stacked like any other.
    shell
        .apply(Action::KeepOnTop {
            window: Some(pinned.get()),
            on: None,
        })
        .unwrap();
    assert!(!shell.is_on_top(pinned));
    shell
        .apply(Action::Focus {
            window: other.get(),
        })
        .unwrap();
    let order: Vec<WindowId> = shell.placements().iter().map(|p| p.window).collect();
    assert_eq!(order.last(), Some(&other), "{order:?}");
}
