//! The icons for what is so now, such as an update that downloads.

use derisk_bar::{Indicator, MenuEntry};
use gpui::{
    AnyElement, ClickEvent, Context, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement as _, Styled, Window, img, px,
};
use mcsapi_components_gpui::Measure;

use super::{Bar, look::Look, menu::Owner, parts::flat, spots::Spots};

impl Bar {
    /// An indicator's drawing, and its percentage if it has one. A click says
    /// in words what it stands for, and picking that opens its page.
    pub(super) fn indicator(
        &self,
        id: SharedString,
        index: usize,
        indicator: &Indicator,
        look: &Look,
        cx: &Context<Self>,
    ) -> AnyElement {
        let spot = Spots::chip(index);
        let percent = indicator.percent.map(|percent| format!("{percent}%"));
        let picture = match self.icons.get(&indicator.drawing()) {
            Some(picture) => img(picture).flex_none().size(px(16.0)).into_any_element(),
            None => self.glyphs.show("dialog-information", 16.0, look.ink),
        };
        let (name, label) = (indicator.id.clone(), indicator.label.clone());
        flat(id, indicator.spoken(), look)
            .relative()
            .gap(Measure::space(4.0))
            .text_color(look.ink)
            .child(self.spots.track(spot))
            .child(picture)
            .children(percent)
            .on_click(cx.listener(
                move |this, _: &ClickEvent, window: &mut Window, cx: &mut Context<Self>| {
                    let says = MenuEntry::item("open", label.clone());
                    let at = this.spots.bounds(spot);
                    this.open_menu(Owner::Indicator(name.clone()), vec![says], at, window, cx)
                        .detach();
                },
            ))
            .into_any_element()
    }
}
