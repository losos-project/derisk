//! What a notification looks like.

use derisk_words::t;
use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement as _, IntoElement, ParentElement,
    Render, Role, Stateful, StatefulInteractiveElement as _, Styled, Window, div,
    prelude::FluentBuilder as _, px, relative,
};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant, Measure, Tokens};

use super::{Card, CardsView, Reply};
use crate::overlay::Fit;
use derisk_gpui_kit::{
    frame::Frame,
    say::{Named, Reads},
};

impl CardsView {
    /// How many lines of its body a card shows before cutting it short.
    const BODY_LINES: usize = 4;
    /// A line of text, so that cards end on whole pixels.
    const LINE: f32 = 17.0;
    /// Room around what is in a card, the border included.
    const PADDING: f32 = 17.0;

    fn card(&self, card: &Card, t: &Tokens, cx: &mut Context<Self>) -> Stateful<Div> {
        let id = card.id;
        let text = |text: &str| div().w_full().child(text.to_owned());
        let mut content = div()
            .flex()
            .flex_col()
            .gap(Measure::space(4.0))
            .child(self.header(card, t, cx));
        if !card.summary.is_empty() {
            content = content.child(text(&card.summary));
        }
        if !card.body.is_empty() {
            let body = text(&card.body).line_clamp(Self::BODY_LINES);
            content = content.child(body.text_ellipsis());
        }
        if let Some(percent) = card.percent {
            content = content.child(Self::progress(percent, t));
        }
        if !card.actions.is_empty() {
            content = content.child(Self::actions(card, cx));
        }
        div()
            .id(("card", id))
            .named(Role::Alert, card.name().to_owned())
            .when(!card.body.is_empty(), |line| {
                line.aria_description(card.body.clone())
            })
            .relative()
            .flex_none()
            .p(Measure::space(Self::PADDING))
            .when(card.opens, |card| {
                card.on_click(cx.listener(move |this, _: &ClickEvent, _, _| {
                    this.reply(Reply::Open(id));
                }))
            })
            .child(content)
            .child(self.slots.note(id.into()))
    }

    /// Who sent it, and the × that dismisses it.
    fn header(&self, card: &Card, t: &Tokens, cx: &mut Context<Self>) -> Div {
        let id = card.id;
        let close = div()
            .id("dismiss")
            .named(Role::Button, t!("Dismiss"))
            .flex_none()
            .h_full()
            .flex()
            .items_center()
            .child(self.glyphs.show("window-close", 12.0, t.foreground))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                cx.stop_propagation();
                this.reply(Reply::Dismiss(id));
            }));
        div()
            .h(px(18.0))
            .flex()
            .items_center()
            .gap(Measure::space(8.0))
            .child(
                div()
                    .flex_1()
                    .truncate()
                    .text_size(Measure::text(12.0))
                    .reads("app", card.app.clone()),
            )
            .child(close)
    }

    fn progress(percent: u8, t: &Tokens) -> Stateful<Div> {
        let bar = || div().h(px(8.0)).rounded_full();
        let done = relative(f32::from(percent.min(100)) / 100.0);
        div()
            .id("progress")
            .named(Role::ProgressIndicator, t!("Progress"))
            .aria_numeric_value(percent.min(100).into())
            .aria_max_numeric_value(100.0)
            .pt(Measure::space(4.0))
            .child(bar().bg(t.muted).child(bar().w(done).bg(t.primary)))
    }

    fn actions(card: &Card, cx: &mut Context<Self>) -> Div {
        let id = card.id;
        let buttons = card.actions.iter().enumerate().map(|(index, action)| {
            let (this, key) = (cx.entity().downgrade(), action.key.clone());
            Button::new(action.label.clone())
                .id(index)
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Sm)
                .on_click(move |_, _, cx| {
                    cx.stop_propagation();
                    let reply = Reply::Action(id, key.clone());
                    let _ = this.update(cx, |this, _| this.reply(reply));
                })
        });
        div()
            .pt(Measure::space(6.0))
            .flex()
            .flex_wrap()
            .gap_x(Measure::space(8.0))
            .gap_y(Measure::space(4.0))
            .children(buttons)
    }
}

impl Render for CardsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Tokens::get(cx);
        let root = Frame::root(cx)
            .bg(t.card)
            .text_size(Measure::text(14.0))
            .font_weight(FontWeight::NORMAL)
            .line_height(px(Self::LINE));
        self.slots.clear();
        if self.cards.list.is_empty() {
            return root;
        }
        let list = self.cards.list.iter().map(|card| self.card(card, &t, cx));
        let list = list.collect::<Vec<_>>();
        let slots = self.slots.clone();
        root.child(
            div()
                .relative()
                .flex_none()
                .w(px(self.cards.width))
                .flex()
                .flex_col()
                .children(list)
                .child(Fit::around(0.0, move || slots.title::<Self>())),
        )
    }
}
