//! The lock screen and the login screen draw the same thing: the theme's
//! background over the whole output, the clock and the date, and a centred
//! column below them that the screen fills.

use derisk_time::Clock;
use gpui::{
    AnyElement, App, Div, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, px,
    relative,
};
use mcsapi_components_gpui::Tokens;

use crate::{frame::Frame, theme::DesktopTheme};

use super::Wallpaper;

/// The pieces of the shared look.
#[derive(Clone, Copy, Debug)]
pub struct LoginLook;

impl LoginLook {
    /// How wide the column under the clock is.
    const COLUMN: f32 = 320.0;
    /// How tall a line is, in its font size: egui's rows under this font,
    /// so the screens keep the layout they had.
    pub const LEADING: f32 = 1.21;
    /// What egui puts between two widgets.
    const GAP: f32 = 3.0;

    /// The whole screen: the clock, the date and `column` under them, over
    /// the default wallpaper and `picture` when there is one.
    #[must_use]
    pub fn screen(
        cx: &App,
        clock: &Clock,
        picture: Option<AnyElement>,
        column: impl IntoElement,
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
            div()
                .w(px(Self::COLUMN))
                .flex()
                .flex_col()
                .items_center()
                .child(
                    div()
                        .text_size(px(64.0))
                        .font_weight(FontWeight::NORMAL)
                        .child(clock.time_label()),
                )
                .child(
                    div()
                        .pt(px(Self::GAP))
                        .text_size(px(18.0))
                        .child(clock.date_label()),
                )
                .child(div().h(px(32.0 + Self::GAP)))
                .child(column),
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
            .pt(px(8.0 + Self::GAP))
            .min_h(px(14.0 * Self::LEADING + 8.0 + Self::GAP))
            .text_size(px(14.0))
            .text_center()
            .text_color(color)
            .child(text.into())
    }
}
