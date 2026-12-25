//! The question before an order that loses something.

use derisk_machines::{Act, Confirm};
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonVariant, Tokens};

use super::Machines;
use derisk_gpui_kit::frame::Frame;

impl Machines {
    /// Force off and Remove lose something, so they ask first, in a card at
    /// the top of the page.
    pub(super) fn confirmation(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let t = Tokens::get(cx);
        let (question, button, act, name) = match self.model.confirm.as_ref()? {
            Confirm::ForceOff(name) => (
                format!("Force {name} off? Whatever it has not saved is lost."),
                "Force off",
                Act::ForceOff,
                name.clone(),
            ),
            Confirm::Remove(name) => (
                format!("Remove {name} and its disk? Its files cannot be brought back."),
                "Remove",
                Act::Remove,
                name.clone(),
            ),
        };
        let confirm = Button::new(button)
            .variant(ButtonVariant::Destructive)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.model.confirm = None;
                let machine = this.model.machines.iter().find(|m| m.name == name).cloned();
                if let Some(machine) = machine {
                    this.model.act(act, &machine);
                }
                cx.notify();
            }));
        let cancel = Button::new("Cancel")
            .variant(ButtonVariant::Outline)
            .on_click(cx.listener(|this, _, _, cx| {
                this.model.confirm = None;
                cx.notify();
            }));
        let body = Frame::body().child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                // As wide as its words, up to the card: the buttons go under it.
                .child(div().flex_auto().max_w_full().child(question))
                .child(
                    div()
                        .flex_none()
                        .flex()
                        .gap(px(8.0))
                        .child(cancel)
                        .child(confirm),
                ),
        );
        Some(Frame::striped_card(cx, t.destructive, body).into_any_element())
    }
}
