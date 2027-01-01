//! The icons for what is so now, such as an update that downloads.

use derisk_bar::{Chip, Indicator, MenuEntry};
use gpui::{
    AnyElement, AnyWindowHandle, ClickEvent, Context, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement as _, Styled, Window, img, px,
};
use mcsapi_components_gpui::Measure;

use super::{Bar, look::Look, menu::Owner, parts::flat, spots::Spots};

/// The open menu of an indicator, and the state that it says in words.
pub(super) struct Said {
    id: String,
    label: String,
    menu: AnyWindowHandle,
}

impl Said {
    /// Whether the indicator `id` among `chips` still has the words `label`.
    fn holds(id: &str, label: &str, chips: &[Chip]) -> bool {
        chips.iter().any(|chip| match chip {
            Chip::Indicator(told) => told.id == id && told.label == label,
            _ => false,
        })
    }
}

impl Bar {
    /// Closes the menu of an indicator that is gone, or in another state: it
    /// would say what is no longer so.
    pub(super) fn close_outdated(&mut self, cx: &mut Context<Self>) {
        let chips = &self.content.chips;
        let outdated = self
            .said
            .take_if(|said| !Said::holds(&said.id, &said.label, chips));
        if let Some(said) = outdated {
            // The bar hears of a menu that closes, so this has to wait until
            // the bar's own update is over.
            cx.defer(move |cx| {
                // One that the person closed is no longer there.
                let _ = said.menu.update(cx, |_, window, _| window.remove_window());
            });
        }
    }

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
                    let (id, label) = (name.clone(), label.clone());
                    let says = MenuEntry::item("open", label.clone());
                    let at = this.spots.bounds(spot);
                    let owner = Owner::Indicator(id.clone());
                    let opening = this.open_menu(owner, vec![says], at, window, cx);
                    cx.spawn(async move |this, cx| {
                        let opened = opening.await;
                        let _ = this.update(cx, |this, cx| {
                            this.said = opened.map(|menu| Said { id, label, menu });
                            // The state may have changed while it opened.
                            this.close_outdated(cx);
                        });
                    })
                    .detach();
                },
            ))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests;
