//! The setup shows no word twice.

use derisk_gpui_kit::reading::Sealed;
use derisk_setup::{Setup, Step};
use gpui::AppContext as _;

use super::{Keymap, SetupView};
use crate::tests::Twice;

#[test]
fn no_word_is_twice() {
    Sealed::run("setup::tests::no_word_is_twice", |_| {
        let mut twice = Twice::default();
        let pages = [
            Step::Language,
            Step::Keyboard,
            Step::TimeZone,
            Step::Network,
            Step::Account,
        ];
        for page in pages {
            let mut state = Setup::new(true);
            state.go(page);
            // What the system calls them, which the list takes over.
            let layouts = state.layouts.iter().map(|layout| &layout.description);
            let names = layouts.chain(state.zones.iter());
            let names = names.cloned().collect::<Vec<_>>().join(" ") + " us gb ada";
            twice.read(&format!("{page:?}"), &names, |window, cx| {
                cx.new(|cx| SetupView::new(state, Keymap::connect(None), window, cx))
            });
        }
        twice.nothing();
    });
}
