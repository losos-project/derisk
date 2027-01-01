//! A screen too narrow for an app's menus: they are at the bottom.

use super::frame_of;
use derisk_bar::{Menu, MenuEntry};
use derisk_geom::geom::rect;
use derisk_shell::shell::{Dock, Shell};
use mcsapi::WindowId;

pub(super) fn narrow() -> Shell {
    Shell::new(rect(0, 0, 390, 780), false)
}

pub(super) fn item(label: &str, shortcut: Option<&str>, enabled: bool) -> MenuEntry {
    MenuEntry::Item {
        id: label.into(),
        label: label.into(),
        shortcut: shortcut.map(Into::into),
        enabled,
        mark: None,
    }
}

pub(super) fn menu(title: &str, entries: Vec<MenuEntry>) -> Menu {
    Menu {
        title: title.into(),
        entries,
    }
}

/// An app whose window has `count` menus, the shell's own included.
fn with_menus(shell: &mut Shell, count: usize) -> WindowId {
    let (window, _) = shell.map_window("editor", "notes.txt");
    let menus = (1..count).map(|n| menu(&format!("Menu {n}"), vec![item("Do", None, true)]));
    shell.menus.register_app(window.get(), menus.collect());
    window
}

#[test]
fn only_a_narrow_screen_has_buttons_at_the_bottom() {
    assert_eq!(super::desktop().dock(), None);
    assert!(Shell::new(rect(0, 0, 599, 900), false).dock().is_some());
    assert!(Shell::new(rect(0, 0, 600, 900), false).dock().is_none());
}

#[test]
fn a_screen_that_becomes_narrow_gets_them_and_gives_them_back() {
    let mut shell = super::desktop();
    let window = with_menus(&mut shell, 3);
    assert_eq!(shell.bar(None).menus.len(), 3);
    shell.set_output(rect(0, 0, 390, 780), false);
    let dock = shell.dock().expect("a narrow screen has a dock");
    assert_eq!(shell.bar(None).menus, []);
    let frame = frame_of(&shell, window);
    assert!(frame.loc.y + frame.size.h <= dock.area().loc.y, "{frame:?}");
    shell.set_output(rect(0, 0, 1920, 1080), false);
    assert_eq!(shell.dock(), None);
    assert_eq!(shell.bar(None).menus.len(), 3);
}

#[test]
fn the_bar_names_only_the_app() {
    let mut shell = narrow();
    shell.map_window("editor", "notes.txt");
    let bar = shell.bar(None);
    let focused = bar.focused.expect("the window has the focus");
    assert_ne!(focused.title, "notes.txt");
    assert_eq!(focused.icon, None);
    assert_eq!(bar.date, None);
    assert!(bar.room.is_tight());
}

#[test]
fn up_to_four_menus_stand_and_more_are_folded() {
    let heights = [4, 5].map(|count| {
        let mut shell = narrow();
        with_menus(&mut shell, count);
        assert_eq!(shell.actions().len(), count);
        shell.dock().unwrap().actions()
    });
    assert_eq!(Dock::most_standing(), 4);
    assert!(heights[0] > heights[1], "{heights:?}");
    assert_eq!(narrow().dock().unwrap().actions(), 0);
}

#[test]
fn the_three_buttons_fill_the_bottom_edge() {
    let dock = narrow().dock().unwrap();
    let [left, middle, right] = [0, 1, 2].map(|index| dock.button(index));
    assert_eq!(left.loc.x, 0);
    assert_eq!(left.loc.x + left.size.w, middle.loc.x);
    assert_eq!(middle.loc.x + middle.size.w, right.loc.x);
    assert_eq!(right.loc.x + right.size.w, 390);
    assert_eq!(right.loc.y + right.size.h, 780);
}

#[test]
fn a_finger_gets_larger_buttons() {
    let touch = Shell::new(rect(0, 0, 390, 780), true).dock().unwrap();
    assert!(touch.buttons() > narrow().dock().unwrap().buttons());
}

#[test]
fn the_actions_are_those_of_the_window_in_front() {
    let mut shell = narrow();
    shell.open_actions(true);
    assert!(!shell.actions_open(), "there is no window");
    with_menus(&mut shell, 5);
    shell.open_actions(true);
    assert!(shell.actions_open());
    let (other, _) = shell.map_window("player", "song");
    assert_eq!(shell.focused(), Some(other));
    assert!(!shell.actions_open());
}

#[test]
fn a_narrow_screen_offers_nothing_to_tile_with() {
    let mut shell = narrow();
    shell.map_window("editor", "notes.txt");
    let menus = shell.actions();
    assert_eq!(menus.len(), 1);
    assert_eq!(menus[0].entries.len(), 2, "minimize and close");
}
