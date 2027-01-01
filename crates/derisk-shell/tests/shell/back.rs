//! Going back: a swipe from the edge, and what it leaves.

use super::narrow::{item, menu, narrow};
use derisk_actions::action::{Action, Effect};
use derisk_shell::shell::{Edge, Shell};

fn back(shell: &mut Shell) -> Vec<Effect> {
    shell.apply(Action::Back).expect("going back always works")
}

fn open(shell: &mut Shell, action: Action) {
    shell.apply(action).unwrap();
}

/// A narrow screen with one app, whose menu goes back if `enabled`.
fn browser(enabled: bool) -> Shell {
    let mut shell = narrow();
    let (window, _) = shell.map_window("browser", "News");
    let go = menu("Go", vec![item("Back", Some("Alt+Left"), enabled)]);
    shell.menus.register_app(window.get(), vec![go]);
    shell
}

#[test]
fn a_press_at_an_edge_waits_and_becomes_a_swipe_inwards() {
    let shell = narrow();
    for (from, inwards) in [(3, 1), (387, -1)] {
        let at = |reach: i32, down: i32| (from + reach * inwards, 300 + down);
        assert_eq!(shell.edge_press(at(0, 0), at(0, 0)), Edge::Waits);
        assert_eq!(shell.edge_press(at(0, 0), at(2, 30)), Edge::Passes);
        let Edge::Swiped(swipe) = shell.edge_press(at(0, 0), at(12, 4)) else {
            panic!("it moved in from the edge");
        };
        assert!(!swipe.goes_back());
        assert_eq!(swipe.from_left(), inwards > 0);
    }
}

#[test]
fn a_press_elsewhere_is_for_what_is_under_it() {
    let shell = narrow();
    let buttons = shell.dock().unwrap().area().loc.y;
    for from in [(100, 300), (3, 2), (3, buttons + 1)] {
        assert_eq!(shell.edge_press(from, from), Edge::Passes, "{from:?}");
    }
    let wide = super::desktop();
    assert_eq!(wide.edge_press((3, 300), (60, 300)), Edge::Passes);
}

#[test]
fn a_swipe_goes_back_once_it_is_far_enough_in() {
    let mut shell = narrow();
    assert!(!shell.swipe_to((90, 300)), "there is none yet");
    let Edge::Swiped(swipe) = shell.edge_press((3, 300), (20, 300)) else {
        panic!("it moved in from the edge");
    };
    shell.set_swipe(Some(swipe));
    assert!(shell.swipe_to((90, 300)));
    assert!(shell.swipe().unwrap().goes_back());
    assert!(shell.swipe_to((10, 300)), "it can be taken back");
    assert!(!shell.swipe().unwrap().goes_back());
}

#[test]
fn back_leaves_what_covers_the_app_first() {
    let mut shell = browser(true);
    let visible = Some(true);
    open(&mut shell, Action::Overview { visible });
    open(&mut shell, Action::Palette { visible });
    assert!(shell.palette_visible());
    assert_eq!(back(&mut shell), []);
    assert!(!shell.palette_visible() && shell.overview_visible());
    assert_eq!(back(&mut shell), []);
    assert!(!shell.overview_visible());

    shell.open_actions(true);
    assert_eq!(back(&mut shell), []);
    assert!(!shell.actions_open());
}

#[test]
fn back_picks_the_item_of_an_app_that_has_one() {
    let mut shell = browser(true);
    let effects = back(&mut shell);
    assert!(!effects.is_empty() && !shell.overview_visible());
    assert!(!matches!(effects[0], Effect::Back { .. }), "{effects:?}");
}

#[test]
fn back_leaves_an_app_that_can_go_no_further() {
    let mut shell = browser(false);
    assert_eq!(back(&mut shell), []);
    assert!(shell.overview_visible());
}

#[test]
fn back_asks_an_app_that_lists_nothing_with_the_key() {
    let mut shell = narrow();
    assert_eq!(back(&mut shell), [], "there is no window");
    let (window, _) = shell.map_window("game", "Level 1");
    let window = window.get();
    assert_eq!(back(&mut shell), [Effect::Back { window }]);
}
