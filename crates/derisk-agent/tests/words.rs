//! The Agent's window shows no word twice.

use std::fmt::Write as _;

use derisk_agent::window::Agent;
use derisk_agent_core::store::Store;
use derisk_gpui_kit::reading::{Screen, Sealed};
use gpui::AppContext as _;

/// The window, and what it shows twice.
struct Reader {
    screen: Screen<Agent>,
    found: String,
}

impl Reader {
    fn open(store: Store) -> Self {
        let build = |window: &mut gpui::Window, cx: &mut gpui::App| {
            cx.new(|cx| Agent::new(store, None, window, cx))
        };
        Self {
            screen: Screen::open(1440.0, build).unwrap(),
            found: String::new(),
        }
    }

    /// Presses each of `way`, then reads the window.
    fn read(&mut self, way: &[&str]) {
        for text in way {
            assert!(self.screen.press(text).unwrap(), "no {text}");
        }
        let twice = self
            .screen
            .words("Agent")
            .unwrap()
            .twice(&["Dandelion", "GTK"]);
        if !twice.is_empty() {
            let lines = self.screen.lines().unwrap();
            writeln!(self.found, "{way:?} shows twice:\n{twice}in {lines:#?}").unwrap();
        }
    }
}

#[test]
fn no_word_is_twice_in_the_agent() {
    Sealed::run("no_word_is_twice_in_the_agent", |home| {
        let mut empty = Reader::open(Store::open(home.join("empty")).unwrap());
        empty.read(&[]);
        let store = Store::open(home.join("full")).unwrap();
        store.new_project("Dandelion", Vec::new()).unwrap();
        let mut full = Reader::open(store);
        let ways = [
            &[][..],
            &["Dandelion"],
            &["Pull requests"],
            &["MCP"],
            &["New server"],
            &["More"],
            &["Not set up with the wizard."],
            &["Set up", "A Flatpak", "A web page in WASM"],
            &["Next"],
            &["Next"],
        ];
        for way in ways {
            full.read(way);
        }
        // What the package needs before the last pages open.
        assert!(full.screen.press("todo").unwrap());
        full.screen.write("dandelion").unwrap();
        full.read(&["Next"]);
        let found = empty.found + &full.found;
        assert!(found.is_empty(), "{found}");
    });
}
