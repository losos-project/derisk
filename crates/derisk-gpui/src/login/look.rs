//! The lock screen and the login screen draw the same thing: the theme's
//! background over the whole output, the clock and the date, and a centred
//! column below them that the screen fills.

use derisk_time::Clock;
use gpui::{
    AnyElement, App, Div, FontWeight, ParentElement, SharedString, Styled, div, px, relative,
};
use mcsapi_components_gpui::{ScrollArea, Tokens};

use crate::{frame::Frame, theme::DesktopTheme};

use super::Wallpaper;

/// The pieces of the shared look.
#[derive(Clone, Copy, Debug)]
pub struct LoginLook;

impl LoginLook {
    /// How wide the column under the clock is.
    const COLUMN: f32 = 320.0;
    /// The room around it, which the bars that scroll are in.
    const MARGIN: f32 = 12.0;
    /// How tall a line is, in its font size.
    pub const LEADING: f32 = 1.21;
    /// Between any two things.
    const GAP: f32 = 3.0;

    /// The whole screen: the clock, the date and what is in `column` under
    /// them, over the default wallpaper and `picture` when there is one. What
    /// may shrink of it does on a short screen, and then the rest scrolls.
    #[must_use]
    pub fn screen(
        cx: &App,
        clock: &Clock,
        picture: Option<AnyElement>,
        column: impl IntoIterator<Item = AnyElement>,
    ) -> Div {
        let screen = Frame::root(cx)
            .relative()
            .items_center()
            .justify_center()
            .line_height(relative(Self::LEADING));
        let screen = match cx.try_global::<DesktopTheme>() {
            Some(theme) => screen.child(Wallpaper::element(&theme.0)),
            None => screen,
        };
        screen.children(picture).child(
            ScrollArea::down("login")
                .hug()
                .w(px(Self::COLUMN + 2.0 * Self::MARGIN))
                .p(px(Self::MARGIN))
                .items_center()
                .child(
                    div()
                        .flex_none()
                        .text_size(px(64.0))
                        .font_weight(FontWeight::NORMAL)
                        .child(clock.time_label()),
                )
                .child(
                    div()
                        .flex_none()
                        .pt(px(Self::GAP))
                        .text_size(px(18.0))
                        .child(clock.date_label()),
                )
                .child(div().flex_none().h(px(32.0 + Self::GAP)))
                .children(column),
        )
    }

    /// The width a field in the column takes.
    #[must_use]
    pub const fn column_width() -> f32 {
        Self::COLUMN
    }

    /// Who is logging in, above the field.
    #[must_use]
    pub fn who(name: impl Into<SharedString>) -> Div {
        div()
            .flex_none()
            .text_size(px(20.0))
            .font_weight(FontWeight::MEDIUM)
            .pb(px(8.0 + Self::GAP))
            .child(name.into())
    }

    /// The line under the field, red when it reports a failure.
    #[must_use]
    pub fn status(cx: &App, text: impl Into<SharedString>, error: bool) -> Div {
        let t = Tokens::get(cx);
        let color = if error {
            t.destructive
        } else {
            t.muted_foreground
        };
        div()
            .flex_none()
            .pt(px(8.0 + Self::GAP))
            .min_h(px(14.0 * Self::LEADING + 8.0 + Self::GAP))
            .text_size(px(14.0))
            .text_center()
            .text_color(color)
            .child(text.into())
    }
}
