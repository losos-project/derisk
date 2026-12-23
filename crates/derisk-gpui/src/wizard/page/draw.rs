//! A page's words beside the picture, or on paper.

use derisk_scene::{Along, Brand, Room};
use gpui::{
    App, Div, FontWeight, IntoElement, ParentElement, Styled, Window, div,
    prelude::FluentBuilder as _, px, relative,
};
use mcsapi_components_gpui::Tokens;

use super::Page;
use crate::{
    frame::Frame,
    wizard::{Stage, press::Press, stage::Painter},
};

impl Page {
    /// A body grows no taller than this.
    const BODY: f32 = 410.0;
    /// The title, the subtitle and the buttons round about it.
    const ROUND: f32 = 190.0;
    /// The room under a page, where some looks count the pages.
    const FOOT: f32 = 64.0;

    /// The whole screen: the picture on `stage`, and the page with `body`.
    pub fn element(
        mut self,
        body: impl IntoElement,
        stage: &mut Stage,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let view = window.viewport_size();
        let room = Room::new(f32::from(view.width), f32::from(view.height));
        let picture = stage.picture(room, window, cx);
        let screen = Frame::root(cx)
            .relative()
            .overflow_hidden()
            .text_size(px(15.0))
            .line_height(relative(1.45))
            .children(picture);
        let sentence = self.sentence.take().filter(|_| stage.look().has_paper());
        self.credit = stage.look().credit().filter(|_| self.hero);
        let arrived = stage.arrived();
        let words = room.words();
        let Some(sentence) = sentence else {
            let page = self.column(body, room, cx);
            return screen.child(
                Self::at(words.x, words.w)
                    .opacity(arrived)
                    .top(px((1.0 - arrived) * 24.0))
                    .child(page),
            );
        };
        let paper = div()
            .flex()
            .flex_col()
            .max_h_full()
            .bg(Painter::colour(Brand::Ink.colour()))
            .p(px(if room.is_narrow() { 20.0 } else { 38.0 }))
            .child(self.column(body, room, cx).opacity(arrived));
        if room.is_narrow() {
            return screen.child(Self::at(words.x, words.w).child(paper));
        }
        let sheet = room.stage();
        let wide = (sheet.w - room.gutter()).min(660.0);
        screen
            .child(
                Self::at(words.x, words.w).child(
                    div()
                        .text_size(px((room.w * 0.031).clamp(26.0, 52.0)))
                        .line_height(relative(1.24))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(sentence.element()),
                ),
            )
            .child(Self::at(room.w - room.gutter() - wide, wide).child(paper))
    }

    /// A column as tall as the window, what is in it in its middle.
    fn at(x: f32, w: f32) -> Div {
        div()
            .absolute()
            .left(px(x))
            .w(px(w))
            .h_full()
            .pt(px(36.0))
            .pb(px(Self::FOOT))
            .flex()
            .flex_col()
            .justify_center()
    }

    /// The title, the body and the buttons under each other.
    fn column(self, body: impl IntoElement, room: Room, cx: &App) -> Div {
        let t = Tokens::get(cx);
        let large = if self.hero { 0.054 } else { 0.036 };
        let title = (room.w * large).clamp(30.0, Along::mix(60.0, 108.0, f32::from(self.hero)));
        let buttons = div()
            .flex()
            .flex_none()
            .gap(px(12.0))
            .mt(px(26.0))
            .children(self.forward.map(|forward| Press::forward(forward, &t)))
            .children(self.back.map(|back| Press::back(back, &t)));
        div()
            .flex()
            .flex_col()
            .min_h_0()
            .when(self.fills, |page| {
                page.flex_1().max_h(px(Self::BODY + Self::ROUND))
            })
            .child(
                div()
                    .flex_none()
                    .text_size(px(title))
                    .line_height(relative(1.06))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.title),
            )
            .child(
                div()
                    .flex_none()
                    .mt(px(12.0))
                    // Not the body's own: a margin comes off its tallest.
                    .mb(px(22.0))
                    .text_size(px(17.0))
                    .child(self.subtitle),
            )
            .child(
                div()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .max_h(px(Self::BODY))
                    .when(self.fills, Styled::flex_1)
                    .child(body),
            )
            .child(buttons)
            .children(self.credit.map(|credit| {
                div()
                    .flex_none()
                    .mt(px(18.0))
                    .text_size(px(12.0))
                    .text_color(t.muted_foreground)
                    .child(credit)
            }))
    }
}
