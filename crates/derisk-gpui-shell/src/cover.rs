//! What the privacy display says on its cover, drawn by GPUI inside the
//! compositor. The session paints the cover itself, which never waits.

use derisk_words::t;
use gpui::{
    Context, IntoElement, ParentElement, Render, Role, Styled, Window, div, prelude::*, px,
};
use mcsapi_components_gpui::Measure;

use crate::{
    bar::look::Look,
    overlay::{Answers, Fit, Overlay, Title},
};
use derisk_gpui_kit::{
    frame::Frame,
    login::LoginLook,
    say::{Named, Reads},
};

/// What is covered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cover {
    /// The whole screen: a card so wide says why, and uncovers it.
    Screen(u16),
    /// The notifications: a line says so on each.
    Notifications,
}

/// The person pressed "Show anyway".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShowAnyway;

/// The window's root.
pub struct CoverView {
    cover: Option<Cover>,
    answers: Answers<ShowAnyway>,
}

impl Overlay for CoverView {
    type Ask = Cover;
    type Reply = ShowAnyway;

    fn name() -> &'static str {
        "cover"
    }

    fn new(answers: Answers<ShowAnyway>, _: &mut Context<Self>) -> Self {
        Self {
            cover: None,
            answers,
        }
    }

    fn show(&mut self, cover: Option<Cover>, _: &mut Window, cx: &mut Context<Self>) {
        self.cover = cover;
        cx.notify();
    }
}

impl CoverView {
    /// Room between the card's edge and what is in it.
    const PADDING: f32 = 12.0;

    /// The title of the window once `cover` is in it.
    #[must_use]
    pub fn title(cover: Cover) -> String {
        Title::of::<Self>(&format!("{cover:?}"))
    }

    fn card(width: u16, look: &Look, cx: &mut Context<Self>) -> impl IntoElement {
        let hover = look.hover;
        let anyway = Look::press(t!("Show anyway"), look.menu)
            .text_color(look.button)
            .hover(move |button| button.bg(hover))
            .on_click(cx.listener(|this, _, _, _| (this.answers)(ShowAnyway)));
        let title = t!("Someone else may be looking");
        div()
            .id("cover")
            .named(Role::AlertDialog, title)
            .w(px(f32::from(width) - 2.0 * Self::PADDING))
            .flex()
            .flex_col()
            .child(
                div()
                    .text_size(Measure::text(18.0))
                    .text_color(look.strong)
                    .child(title),
            )
            .child(div().pt(Measure::space(7.0)).text_color(look.ink).reads(
                "why",
                t!("The camera sees a second face, so the screen is covered until they look away."),
            ))
            .child(
                div()
                    .pt(Measure::space(15.0))
                    .flex()
                    .justify_end()
                    .child(anyway),
            )
    }
}

impl Render for CoverView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(cover) = self.cover else {
            return Frame::root(cx);
        };
        let screen = matches!(cover, Cover::Screen(_));
        let look = Look::new(screen, 0.0, cx);
        let padding = if screen { Self::PADDING } else { 0.0 };
        let content = div().relative().flex_none();
        let content = match cover {
            Cover::Screen(width) => content.child(Self::card(width, &look, cx)),
            Cover::Notifications => content
                .whitespace_nowrap()
                .text_color(look.ink)
                .child(div().reads("hidden", t!("Hidden while someone else may be looking"))),
        };
        Frame::root(cx)
            .items_start()
            .bg(look.fill)
            .p(px(padding))
            .text_size(Measure::text(13.0))
            .line_height(gpui::relative(LoginLook::LEADING))
            .child(content.child(Fit::around(padding, move || Self::title(cover))))
    }
}
