//! The list of shortcuts shows no word twice.

use std::sync::Arc;

use derisk_gpui_kit::reading::{Screen, Sealed};
use derisk_gpui_shell::{
    guide::{Drawn, Guide, GuideView, Help, Page},
    overlay::Overlay as _,
};
use derisk_settings_model::{Group, Shortcuts};
use gpui::AppContext as _;

use super::Layer;

#[test]
fn no_word_is_twice_in_the_list() {
    Sealed::run("guide::tests::no_word_is_twice_in_the_list", |_| {
        let bound = Shortcuts::default();
        let groups = Group::ALL.map(|group| Layer::group(&bound, group));
        let guide = Guide {
            drawn: Drawn::default(),
            width: 900.0,
            page: Page::Help(Help {
                height: 1800.0,
                columns: groups.chunks(2).map(<[_]>::to_vec).collect(),
            }),
        };
        let mut screen = Screen::open(1280.0, |_, cx| {
            cx.new(|cx| GuideView::new(Arc::new(|_| {}), cx))
        })
        .unwrap();
        let shown = screen.update(|view, window, cx| view.show(Some(guide), window, cx));
        shown.unwrap();
        // The keys, and the places a window snaps to.
        let names = [
            "Super", "Shift", "Ctrl", "Alt", "Tab", "Enter", "Left", "Right", "Top", "Bottom",
            "half",
        ];
        let twice = screen.words("").unwrap().twice(&names);
        assert!(twice.is_empty(), "{twice}");
    });
}
