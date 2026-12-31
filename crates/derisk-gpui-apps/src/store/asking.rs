//! Which stores a search asks besides the lists on this computer, and how
//! they are reached. A store learns the words only when the person chose it.

use derisk_store::{Answer, Source};
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant, Spinner, Switch, Tokens};

use super::Store;

impl Store {
    /// The row of stores to search, or nothing on a computer that has
    /// flatpak's remotes alone.
    pub(super) fn asking(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let sources: Vec<Source> = self.model.askable().collect();
        if sources.is_empty() {
            return None;
        }
        let mut row = div()
            .flex_none()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(6.0))
            .child("Also search");
        let mut refused = Vec::new();
        for source in sources {
            let on = self.model.asks(source);
            row = row.child(
                Button::new(source.name())
                    .id(Self::key(&["ask", source.key()]))
                    .size(ButtonSize::Sm)
                    .variant(if on {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Outline
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.model.ask_too(source, !on);
                        cx.notify();
                    })),
            );
            match self.model.answer(source) {
                Answer::Waiting if on => row = row.child(Spinner::new()),
                Answer::Failed(why) if on => refused.push(why.to_owned()),
                _ => {}
            }
        }
        row = row.children(self.model.tor().map(|on| {
            Switch::new("store-tor", on)
                .label("Through Tor")
                .enabled(self.model.idle())
                .on_change(cx.listener(|this, on: &bool, _, cx| {
                    this.model.set_tor(*on);
                    cx.notify();
                }))
        }));
        let red = Tokens::get(cx).destructive;
        let refused = refused
            .into_iter()
            .map(|why| div().text_color(red).child(why));
        let all = div().flex_none().flex().flex_col().gap(px(4.0));
        Some(all.child(row).children(refused).into_any_element())
    }
}
