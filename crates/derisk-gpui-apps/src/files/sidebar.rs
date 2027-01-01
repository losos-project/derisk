//! The sidebar: the folders the person pinned, the places, the drives, the
//! network shares, and the files of apps and other systems, each apart.

use derisk_words::t;
use std::path::Path;

use gpui::{
    AnyElement, Context, Div, IntoElement, ParentElement, Stateful,
    StatefulInteractiveElement as _, Styled, div,
};
use mcsapi_components_gpui::Tokens;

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
        let mut groups = vec![
            (t!("Pinned"), self.pinned(phone, cx)),
            (t!("Places"), self.places(phone, cx)),
            (t!("Drives"), self.drives(phone, cx)),
            (t!("Network"), self.shares(phone, cx)),
            (t!("Apps and systems"), self.systems(phone, cx)),
        ];
        groups.retain(|(_, entries)| !entries.is_empty());
        let mut groups = groups.into_iter();
        let (title, mut entries) = groups.next().unwrap_or_default();
        for (title, group) in groups {
            entries.extend(Frame::nav_group(cx, phone, title, group));
        }
        Frame::navigation(cx, phone, title, entries)
    }

    fn pinned(&self, phone: bool, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let pinned = self.app.pins.folders().enumerate();
        let entries = pinned.map(|(index, (name, path))| {
            let folder = Folder {
                id: ("pinned", index),
                icon: "folder",
                name: &name,
                path: &path,
            };
            self.folder(folder, phone, cx).into_any_element()
        });
        entries.collect()
    }

    fn places(&self, phone: bool, cx: &mut Context<Self>) -> Vec<AnyElement> {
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
            self.folder(folder, phone, cx).into_any_element()
        });
        entries.collect()
    }

    /// The entry for `folder`, which a click opens.
    pub(super) fn folder(
        &self,
        folder: Folder<'_>,
        phone: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let browser = self.app.browser.as_ref();
        let open = browser.is_some_and(|browser| browser.cwd() == folder.path);
        let target = folder.path.to_owned();
        Frame::nav_item(cx, folder.id, open)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.app.open_place(&target);
                this.sync(cx);
            }))
            .child(self.symbol(folder.icon, cx))
            .child(Self::named(folder.name, phone))
    }

    /// The symbolic icon `name`, as large as an entry has room for.
    pub(super) fn symbol(&self, name: &str, cx: &Context<Self>) -> AnyElement {
        self.glyphs.show(name, 16.0, Tokens::get(cx).foreground)
    }

    /// The name in an entry, cut off where the sidebar ends. On a phone the
    /// entries are tabs, as wide as their names.
    pub(super) fn named(name: &str, phone: bool) -> Div {
        let name = div().whitespace_nowrap().child(name.to_owned());
        if phone {
            return name;
        }
        name.flex_1().min_w_0().overflow_hidden().text_ellipsis()
    }
}
