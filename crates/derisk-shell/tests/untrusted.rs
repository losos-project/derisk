//! What the windows of an untrusted (red) machine may not do to the rest of
//! the desktop.

use derisk_actions::action::Action;
use derisk_geom::{geom::rect, snap::SnapZone};
use derisk_machines::Label;
use derisk_shell::shell::{Error, Mode, Shell, WindowMachine};
use mcsapi::WindowId;

fn desktop() -> Shell {
    Shell::new(rect(0, 0, 1920, 1080), false)
}

fn machine(label: Label) -> WindowMachine {
    WindowMachine {
        name: "mail".into(),
        label,
    }
}

/// A window the machine opens by itself, or (`asked`) because the person
/// opened its app.
fn opens(shell: &mut Shell, label: Label, asked: bool) -> WindowId {
    let (window, _) = shell.map_window("foot", "Foot");
    shell
        .window_from_machine(window, machine(label), asked)
        .unwrap();
    window
}

fn order(shell: &Shell) -> Vec<WindowId> {
    shell.placements().iter().map(|p| p.window).collect()
}

fn wanting(shell: &Shell) -> Vec<WindowId> {
    shell.wanting_attention().collect()
}

fn snap(shell: &mut Shell, zone: SnapZone) {
    shell.apply(Action::Snap { window: None, zone }).unwrap();
}

#[test]
fn an_untrusted_machines_window_cannot_be_kept_on_top() {
    let mut shell = desktop();
    let (window, _) = shell.map_window("foot", "Foot");
    shell
        .set_window_machine(window, machine(Label::Red))
        .unwrap();
    assert!(shell.is_untrusted(window));
    let refused = shell.apply(Action::KeepOnTop {
        window: None,
        on: Some(true),
    });
    assert!(matches!(refused, Err(Error::UntrustedOnTop(name)) if name == "mail"));
    assert!(!shell.is_on_top(window));

    // A trusted machine's window may be, until the compositor learns the
    // window is the untrusted machine's after all.
    let (other, _) = shell.map_window("foot", "Foot");
    shell
        .set_window_machine(other, machine(Label::Blue))
        .unwrap();
    shell
        .apply(Action::KeepOnTop {
            window: None,
            on: Some(true),
        })
        .unwrap();
    assert!(shell.is_on_top(other));
    shell
        .set_window_machine(other, machine(Label::Red))
        .unwrap();
    assert!(!shell.is_on_top(other));
}

#[test]
fn an_untrusted_machines_new_window_waits_for_the_person() {
    let mut shell = desktop();
    let (a, _) = shell.map_window("terminal", "sh");
    snap(&mut shell, SnapZone::Maximize);
    let red = opens(&mut shell, Label::Red, false);
    assert_eq!(shell.focused(), Some(a));
    assert_eq!(wanting(&shell), [red]);
    assert_eq!(order(&shell), [red, a], "it is behind the one in use");

    // Behind a floating window too, and it cannot float over a tiled one.
    shell.apply(Action::Float { window: None }).unwrap();
    let second = opens(&mut shell, Label::Red, false);
    assert_eq!(order(&shell).last(), Some(&a));
    shell.set_parent(second, Some(red)).unwrap();
    shell.set_modal(second, true).unwrap();
    assert_eq!(shell.mode(second), Some(Mode::Tiled));
    assert_eq!(shell.focused(), Some(a));

    // Nor as the dialog of no window.
    let loose = opens(&mut shell, Label::Red, false);
    shell.set_modal(loose, true).unwrap();
    assert_eq!(shell.mode(loose), Some(Mode::Tiled));
    assert_eq!(shell.focused(), Some(a));

    // Picked, it is a window like any other.
    let window = red.get();
    shell.set_parent(second, None).unwrap();
    shell.apply(Action::Focus { window }).unwrap();
    assert_eq!(shell.focused(), Some(red));
}

#[test]
fn a_waiting_window_never_inherits_the_keyboard() {
    let mut shell = desktop();
    let red = opens(&mut shell, Label::Red, false);
    assert_eq!(shell.focused(), None, "typing goes to the palette");
    let (a, _) = shell.map_window("a", "A");
    let (b, _) = shell.map_window("b", "B");
    shell.unmap_window(b).unwrap();
    assert_eq!(shell.focused(), Some(a));
    shell.apply(Action::Minimize { window: None }).unwrap();
    assert_eq!(shell.focused(), None);
    // The person reaches it with the keyboard as well as by a press.
    shell.apply(Action::FocusNext).unwrap();
    assert_eq!(shell.focused(), Some(red));
    assert_eq!(wanting(&shell), []);
}

#[test]
fn a_window_the_person_opened_comes_forward() {
    // An app opened in the untrusted machine, and what it opens in turn.
    let mut shell = desktop();
    shell.map_window("terminal", "sh");
    let app = opens(&mut shell, Label::Red, true);
    assert_eq!(shell.focused(), Some(app));
    let dialog = opens(&mut shell, Label::Red, false);
    shell.set_parent(dialog, Some(app)).unwrap();
    assert_eq!(shell.focused(), Some(dialog));
    assert_eq!(order(&shell).last(), Some(&dialog));
    assert!(matches!(shell.mode(dialog), Some(Mode::Floating { .. })));

    // One opened in the Machines app, and any other machine's window.
    let mut shell = desktop();
    shell.map_window(derisk_machines::APP_ID, "Machines");
    let app = opens(&mut shell, Label::Red, false);
    assert_eq!(shell.focused(), Some(app));
    shell.map_window("terminal", "sh");
    let blue = opens(&mut shell, Label::Blue, false);
    assert_eq!(shell.focused(), Some(blue));
}

#[test]
fn windows_follow_their_machines_label() {
    let mut shell = desktop();
    let window = opens(&mut shell, Label::Red, false);
    shell.relabel_machine("work", Label::Blue);
    assert!(shell.is_untrusted(window));
    shell.relabel_machine("mail", Label::Blue);
    assert_eq!(shell.focused(), Some(window));
    shell.relabel_machine("mail", Label::Red);
    assert!(shell.is_untrusted(window));
}

#[test]
fn an_untrusted_window_cannot_maximize_itself_over_another() {
    let mut shell = desktop();
    let red = opens(&mut shell, Label::Red, true);
    shell
        .apply(Action::SwitchWorkspace { workspace: 2 })
        .unwrap();
    let (a, _) = shell.map_window("terminal", "sh");
    assert_eq!(shell.maximize_asked(red), None);
    assert_eq!((shell.active_workspace(), shell.focused()), (2, Some(a)));
    assert_eq!(wanting(&shell), [red]);

    // In use, it may, as any window may at any time.
    let maximize = |window: WindowId| Action::ToggleMaximize {
        window: Some(window.get()),
    };
    shell.apply(Action::Focus { window: red.get() }).unwrap();
    assert_eq!(shell.maximize_asked(red), Some(maximize(red)));
    assert_eq!(shell.maximize_asked(a), Some(maximize(a)));
}
