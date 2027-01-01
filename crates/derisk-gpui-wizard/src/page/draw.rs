//! A page's words beside the picture, or on paper.

use derisk_scene::{Along, Brand, Room};
use gpui::{
    App, Div, FontWeight, IntoElement, ParentElement, Styled, Window, div,
    prelude::FluentBuilder as _, px, relative,
};
use mcsapi_components_gpui::{Measure, Tokens};

use super::Page;
use crate::{Stage, press::Press, stage::Painter};
use derisk_gpui_kit::frame::Frame;

impl Page {
    /// A body grows no taller than this.
    const BODY: f32 = 410.0;
    /// The title, the subtitle and the buttons round about it.
    const ROUND: f32 = 190.0;
    /// The room under a page, where some looks count the pages.
    const FOOT: f32 = 64.0;
    /// A window lower than this has no room for more than the words.
    const SHORT: f32 = 560.0;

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
            .text_size(Measure::text(15.0))
            .line_height(relative(1.45))
            .children(picture);
        let sentence = self.sentence.take().filter(|_| stage.look().has_paper());
        self.credit = stage
            .look()
            .credit()
            .filter(|_| self.hero && !Self::short(room));
        let arrived = stage.arrived();
        let words = room.words();
        let Some(sentence) = sentence else {
            let page = self.column(body, room, cx);
            return screen.child(
                Self::at(room, true, words.x, words.w)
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
            .p(px(if room.is_narrow() || Self::short(room) {
                20.0
            } else {
                38.0
            }))
            .child(self.column(body, room, cx).opacity(arrived));
        if room.is_narrow() {
            return screen.child(Self::at(room, false, words.x, words.w).child(paper));
        }
        let sheet = room.stage();
        let wide = (sheet.w - room.gutter()).min(660.0);
        screen
            .child(
                Self::at(room, false, words.x, words.w).child(
                    div()
                        .text_size(px((room.w * 0.031).min(room.h * 0.07).clamp(18.0, 52.0)))
                        .line_height(relative(1.24))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(sentence.element()),
                ),
            )
            .child(Self::at(room, false, room.w - room.gutter() - wide, wide).child(paper))
    }

    fn short(room: Room) -> bool {
        room.h < Self::SHORT
    }

    /// A column as tall as the window, what is in it in its middle, clear of
    /// the `dots` that count the pages where a look has them.
    fn at(room: Room, dots: bool, x: f32, w: f32) -> Div {
        let (top, foot) = if Self::short(room) {
            let foot = (room.gutter() * 0.8 + 14.0).max(54.0);
            (16.0, if dots { foot } else { 16.0 })
        } else {
            (36.0, Self::FOOT)
        };
        div()
            .absolute()
            .left(px(x))
            .w(px(w))
            .h_full()
            .pt(px(top))
            .pb(px(foot))
            .flex()
            .flex_col()
            .justify_center()
    }

    /// The title, the body and the buttons under each other.
    fn column(self, body: impl IntoElement, room: Room, cx: &App) -> Div {
        let t = Tokens::get(cx);
        let large = if self.hero && !Self::short(room) {
            0.054
        } else {
            0.036
        };
        let title = (room.w * large).clamp(30.0, Along::mix(60.0, 108.0, f32::from(self.hero)));
        let title = title.min((room.h * 0.1).max(24.0));
        let buttons = div()
            .flex()
            .flex_none()
            .gap(Measure::space(12.0))
            .mt(Measure::space(26.0))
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
                    .mt(Measure::space(12.0))
                    // Not the body's own: a margin comes off its tallest.
                    .mb(Measure::space(22.0))
                    .text_size(Measure::text(17.0))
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
                    .mt(Measure::space(18.0))
                    .text_size(Measure::text(12.0))
                    .child(credit)
            }))
    }
}
