//! The sidebar: the folders the person pinned, the places, the drives, the
//! network shares, and the files of apps and other systems, each apart.

use derisk_words::t;
use std::path::Path;

use gpui::{
    AnyElement, Context, Div, IntoElement, ParentElement, Stateful,
    StatefulInteractiveElement as _, Styled, div,
};

use super::Files;
use derisk_gpui_kit::frame::Frame;

/// An entry that opens a folder.
#[derive(Clone, Copy)]
pub(super) struct Folder<'a> {
    pub(super) id: (&'static str, usize),
    pub(super) icon: &'a str,
    pub(super) name: &'a str,
    pub(super) path: &'a Path,
}

impl Files {
    pub(super) fn sidebar(&self, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        // Where no entry leads, such as a folder inside a drive.
        self.sidebar.at(t!("Places"));
        let mut groups = vec![
            (t!("Pinned"), self.pinned(cx)),
            (t!("Places"), self.places(cx)),
            (t!("Drives"), self.drives(cx)),
            (t!("Network"), self.shares(cx)),
            (t!("Apps and systems"), self.systems(cx)),
        ];
        groups.retain(|(_, entries)| !entries.is_empty());
        let mut groups = groups.into_iter();
        let (title, mut entries) = groups.next().unwrap_or_default();
        for (title, group) in groups {
            entries.extend(Frame::nav_group(cx, title, group));
        }
        Frame::navigation(cx, phone, Some(title), entries)
    }

    fn pinned(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let pinned = self.app.pins.folders().enumerate();
        let entries = pinned.map(|(index, (name, path))| {
            let folder = Folder {
                id: ("pinned", index),
                icon: "folder",
                name: &name,
                path: &path,
            };
            self.folder(folder, cx).into_any_element()
        });
        entries.collect()
    }

    fn places(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        // An app is given files of the person, not of the trash or the system.
        let hidden = |icon| self.picker.is_some() && matches!(icon, "user-trash" | "computer");
        let places = self.app.places().filter(|&(icon, _, _)| !hidden(icon));
        let places = places.enumerate();
        let entries = places.map(|(index, (icon, name, path))| {
            let folder = Folder {
                id: ("place", index),
                icon,
                name,
                path: &path,
            };
            self.folder(folder, cx).into_any_element()
        });
        entries.collect()
    }

    /// The entry for `folder`, which a click opens.
    pub(super) fn folder(&self, folder: Folder<'_>, cx: &mut Context<Self>) -> Stateful<Div> {
        let browser = self.app.browser.as_ref();
        let open = browser.is_some_and(|browser| browser.cwd() == folder.path);
        let target = folder.path.to_owned();
        self.sidebar
            .item(cx, folder.id, folder.name, open)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.app.open_place(&target);
                this.sync(cx);
            }))
            .child(self.glyphs.entry(folder.icon, cx))
            .child(Self::named(folder.name))
    }

    /// The name in an entry, cut off where the sidebar ends.
    pub(super) fn named(name: &str) -> Div {
        div().flex_1().min_w_0().truncate().child(name.to_owned())
    }
}
