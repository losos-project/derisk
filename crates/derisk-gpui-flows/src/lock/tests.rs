//! The lock screen shows no word twice.

use derisk_gpui_kit::reading::Sealed;
use gpui::AppContext as _;

use super::{LockView, Options};
use crate::tests::Twice;

#[test]
fn no_word_is_twice() {
    Sealed::run("lock::tests::no_word_is_twice", |home| {
        let mut twice = Twice::default();
        let options = Options {
            user: "ada".into(),
            switch: true,
            program: home.join("nothing"),
        };
        twice.read("The lock screen", "ada", |window, cx| {
            cx.new(|cx| LockView::new(&options, window, cx))
        });
        twice.nothing();
    });
}
