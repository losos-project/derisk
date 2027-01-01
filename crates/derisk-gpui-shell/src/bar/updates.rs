//! The icons of updates that are downloading, with how far they are.

use derisk_bar::{MenuEntry, Update, Updated};
use gpui::{
    AnyElement, ClickEvent, Context, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement as _, Styled, Window, px,
};

use super::{Bar, look::Look, menu::Owner, parts::flat, spots};

impl Bar {
    /// An update's icon and its percentage. A click says in words what
    /// downloads, and picking that opens the page about it.
    pub(super) fn update(
        &self,
        id: SharedString,
        update: Update,
        look: &Look,
        cx: &Context<Self>,
    ) -> AnyElement {
        let of = update.of;
        let (icon, spot) = match of {
            Updated::System => ("software-update-available", spots::SYSTEM_UPDATE),
            Updated::Apps => ("folder-download", spots::APP_UPDATES),
        };
        let percent = update.percent.map(|percent| format!("{percent}%"));
        flat(id, update.label(), look)
            .relative()
            .gap(px(4.0))
            .text_color(look.ink)
            .child(self.spots.track(spot))
            .child(self.glyphs.show(icon, 16.0, look.ink))
            .children(percent)
            .on_click(cx.listener(
                move |this, _: &ClickEvent, window: &mut Window, cx: &mut Context<Self>| {
                    let says = MenuEntry::item("open", of.downloading());
                    let at = this.spots.bounds(spot);
                    this.open_menu(Owner::Update(of), vec![says], at, window, cx);
                },
            ))
            .into_any_element()
    }
}
