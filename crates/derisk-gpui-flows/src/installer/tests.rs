//! The installer shows no word twice.

use derisk_gpui_kit::reading::Sealed;
use derisk_installer::{Backend, Step};
use gpui::AppContext as _;

use super::InstallerView;
use crate::tests::Twice;

#[test]
fn no_word_is_twice() {
    Sealed::run("installer::tests::no_word_is_twice", |_| {
        let mut twice = Twice::default();
        for page in Step::PAGES {
            let backend = ["/bin/sh", "-c", "read line"].map(str::to_owned);
            let backend = Backend::start(&backend).unwrap();
            twice.read(&format!("{page:?}"), "", |window, cx| {
                cx.new(|cx| {
                    let mut view = InstallerView::new(backend, window, cx);
                    view.state.live = true;
                    view.state.encryption = true;
                    view.state.pin.wanted = true;
                    view.state.go(page);
                    view
                })
            });
        }
        twice.nothing();
    });
}
