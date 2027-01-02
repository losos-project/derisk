//! Windows that have a whole monitor to themselves.

use derisk_actions::action::Action;
use derisk_geom::{
    geom::{inset, rect},
    snap::{Direction, SnapZone},
};
use derisk_machines::Label;
use derisk_shell::shell::{Mode, Monitor, Shell, WindowMachine, WindowPlacement};
use mcsapi::WindowId;

use super::{desktop, frame_of};

/// The whole of the monitor.
fn screen() -> mcsapi::Geometry {
    rect(0, 0, 1920, 1080)
}

fn switch(shell: &mut Shell) {
    let switch = Action::Fullscreen {
        window: None,
        on: None,
    };
    shell.apply(switch).unwrap();
}

fn use_window(shell: &mut Shell, window: WindowId) {
    let window = window.get();
    shell.apply(Action::Focus { window }).unwrap();
}

fn placed(shell: &Shell, window: WindowId) -> Option<WindowPlacement> {
    let mut placements = shell.placements().into_iter();
    placements.find(|p| p.window == window)
}

#[test]
fn a_fullscreen_window_covers_the_bar_and_returns_to_its_tile() {
    let mut shell = desktop();
    shell.map_window("a", "A");
    let (b, _) = shell.map_window("b", "B");
    let tile = frame_of(&shell, b);
    switch(&mut shell);
    let window = placed(&shell, b).unwrap();
    assert_eq!((window.frame, window.client), (screen(), screen()));
    assert_eq!(window.mode, Mode::Fullscreen);
    assert!(shell.is_fullscreen() && shell.bars_away());
    switch(&mut shell);
    assert_eq!(frame_of(&shell, b), tile);
    assert!(!shell.is_fullscreen() && !shell.bars_away());
}

#[test]
fn it_returns_to_where_it_floated_or_was_snapped() {
    let mut shell = desktop();
    let (window, _) = shell.map_window("a", "A");
    shell.apply(Action::Float { window: None }).unwrap();
    let floating = shell.mode(window);
    assert!(matches!(floating, Some(Mode::Floating { .. })));
    switch(&mut shell);
    switch(&mut shell);
    assert_eq!(shell.mode(window), floating);
    let zone = SnapZone::Left;
    shell.apply(Action::Snap { window: None, zone }).unwrap();
    switch(&mut shell);
    // Super+Down leaves it too, rather than putting the window away.
    let direction = Direction::Down;
    let down = Action::Nudge {
        window: None,
        direction,
    };
    shell.apply(down).unwrap();
    assert_eq!(shell.mode(window), Some(Mode::Snapped { zone }));
}

#[test]
fn maximized_and_fullscreen_are_left_one_after_the_other() {
    let mut shell = desktop();
    let (window, _) = shell.map_window("a", "A");
    let maximize = Action::ToggleMaximize { window: None };
    shell.apply(maximize.clone()).unwrap();
    let maximized = shell.mode(window);
    switch(&mut shell);
    switch(&mut shell);
    assert_eq!(shell.mode(window), maximized);
    shell.apply(maximize.clone()).unwrap();
    assert_eq!(shell.mode(window), Some(Mode::Tiled));
    // Maximizing what is fullscreen leaves that.
    switch(&mut shell);
    shell.apply(maximize.clone()).unwrap();
    assert_eq!(shell.mode(window), maximized);
    shell.apply(maximize).unwrap();
    assert_eq!(shell.mode(window), Some(Mode::Tiled));
}

#[test]
fn it_is_put_away_while_another_tile_is_in_use() {
    let mut shell = desktop();
    let (film, _) = shell.map_window("mpv", "Film");
    switch(&mut shell);
    let (other, _) = shell.map_window("a", "A");
    assert!(!shell.is_fullscreen());
    assert_eq!(placed(&shell, film), None);
    assert_eq!(frame_of(&shell, other), shell.work_area());
    use_window(&mut shell, film);
    assert!(shell.is_fullscreen());
    assert_eq!(frame_of(&shell, film), screen());
}

#[test]
fn its_dialogs_show_over_it() {
    let mut shell = desktop();
    let (film, _) = shell.map_window("mpv", "Film");
    switch(&mut shell);
    let (dialog, _) = shell.map_window("mpv", "Open");
    shell.set_parent(dialog, Some(film)).unwrap();
    assert!(shell.is_fullscreen());
    let order: Vec<_> = shell.placements().iter().map(|p| p.window).collect();
    assert_eq!(order, [film, dialog]);
}

#[test]
fn it_covers_its_own_monitor_and_no_other() {
    let mut shell = desktop();
    let right = rect(1920, 0, 1280, 1024);
    let monitors = [("DP-1", screen()), ("DP-2", right)];
    let monitors = monitors.map(|(name, area)| Monitor::new(name, area));
    shell.set_monitors(monitors.to_vec(), false);
    let (left, _) = shell.map_window("a", "A");
    let beside = frame_of(&shell, left);
    shell.pointer_down((2500, 500), 0).unwrap();
    let (film, _) = shell.map_window("mpv", "Film");
    switch(&mut shell);
    assert_eq!(frame_of(&shell, film), right);
    assert_eq!(frame_of(&shell, left), beside);
    // The bar is on the main monitor, which the film leaves alone.
    assert!(shell.is_fullscreen() && !shell.bars_away());
    assert_eq!(shell.fullscreen_on(screen()), None);
}

#[test]
fn an_untrusted_machines_window_keeps_its_label_around_it() {
    let mut shell = desktop();
    let (window, _) = shell.map_window("foot", "Foot");
    let machine = WindowMachine {
        name: "mail".into(),
        label: Label::Red,
    };
    shell.set_window_machine(window, machine).unwrap();
    switch(&mut shell);
    let placed = placed(&shell, window).unwrap();
    assert_eq!(placed.frame, screen());
    assert_eq!(placed.client, inset(screen(), 3));
}

#[test]
fn an_untrusted_machine_cannot_cover_the_window_in_use() {
    let mut shell = desktop();
    let (red, _) = shell.map_window("foot", "Foot");
    let machine = WindowMachine {
        name: "mail".into(),
        label: Label::Red,
    };
    shell.set_window_machine(red, machine).unwrap();
    shell.map_window("a", "A");
    assert_eq!(shell.fullscreen_asked(red, true), None);
    assert!(shell.wanting_attention().any(|window| window == red));
    use_window(&mut shell, red);
    let asked = shell.fullscreen_asked(red, true);
    assert!(matches!(
        asked,
        Some(Action::Fullscreen { on: Some(true), .. })
    ));
}
