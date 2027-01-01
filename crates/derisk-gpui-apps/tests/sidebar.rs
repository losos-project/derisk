//! The sidebar of a narrow window is folded away until the bar under the page
//! is pressed.

use derisk_gpui_apps::monitor::Monitor;
use derisk_gpui_kit::{
    CloseSidebar,
    reading::{Screen, Sealed},
};
use gpui::{AppContext as _, Keystroke};

/// The System Monitor in a window of its own.
struct Opened(Screen<Monitor>);

impl Opened {
    fn new(width: f32) -> Self {
        let screen = Screen::open(width, |window, cx| cx.new(|cx| Monitor::new(window, cx)));
        Self(screen.unwrap())
    }

    fn shows(&mut self, name: &str) -> bool {
        self.0.lines().unwrap().iter().any(|line| line == name)
    }

    /// Opens the sidebar by the bar, which has the name of the open page.
    fn unfold(&mut self) {
        assert!(!self.shows("Resources"));
        assert!(self.0.press("Processes").unwrap());
        assert!(self.shows("Resources"));
    }
}

#[test]
fn a_wide_window_has_it_beside_the_page() {
    Sealed::run("a_wide_window_has_it_beside_the_page", |_| {
        let mut monitor = Opened::new(1000.0);
        assert!(monitor.shows("Processes") && monitor.shows("Resources"));
    });
}

#[test]
fn a_page_picked_in_it_folds_it_again() {
    Sealed::run("a_page_picked_in_it_folds_it_again", |_| {
        let mut monitor = Opened::new(390.0);
        monitor.unfold();
        assert!(monitor.0.press("Resources").unwrap());
        assert!(!monitor.shows("Processes"), "it is folded");
        assert!(monitor.shows("Resources"), "the bar says what is open");
    });
}

#[test]
fn going_back_folds_it() {
    Sealed::run("going_back_folds_it", |_| {
        let mut monitor = Opened::new(390.0);
        for key in ["escape", "alt-left"] {
            monitor.unfold();
            monitor.0.press_key(Keystroke::parse(key).unwrap()).unwrap();
        }
        // As the desktop does for a swipe, through the menu.
        monitor.unfold();
        let close = |_: &mut Monitor, window: &mut gpui::Window, cx: &mut gpui::Context<_>| {
            window.dispatch_action(Box::new(CloseSidebar), cx);
        };
        monitor.0.update(close).unwrap();
        assert!(!monitor.shows("Resources"));
    });
}
