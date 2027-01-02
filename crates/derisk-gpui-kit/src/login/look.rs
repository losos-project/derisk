//! The lock screen and the login screen draw the same thing: the theme's
//! background over the whole output, the clock and the date at the top, and
//! a centred column that the screen fills.

use derisk_time::Clock;
use gpui::{
    AnyElement, App, Div, FontWeight, ParentElement, SharedString, Styled, div, px, relative,
};
use mcsapi_components_gpui::{Measure, ScrollArea, Tokens};
use mcsapi_theme::{Scheme, Theme};

use crate::{frame::Frame, theme::DesktopTheme};

use super::Wallpaper;

/// The pieces of the shared look.
#[derive(Clone, Copy, Debug)]
pub struct LoginLook;

impl LoginLook {
    /// How wide the column in the middle is.
    const COLUMN: f32 = 320.0;
    /// The room around it, which the bars that scroll are in.
    const MARGIN: f32 = 12.0;
    /// How tall a line is, in its font size.
    pub const LEADING: f32 = 1.21;
    /// Between any two things.
    const GAP: f32 = 3.0;
    /// Above the clock, which keeps it below a display's notch: those are
    /// under 40 px tall.
    const TOP: f32 = 56.0;

    /// The whole screen: the clock and the date at the top and `column` in
    /// the middle, over the default `wallpaper` and `picture` when there is
    /// one. On a short screen `column` moves down to stay clear of the
    /// clock, and scrolls once it has no more room.
    #[must_use]
    pub fn screen(
        cx: &App,
        clock: &Clock,
        (wallpaper, picture): (Wallpaper, Option<AnyElement>),
        column: impl IntoIterator<Item = AnyElement>,
    ) -> Div {
        let screen = Frame::root(cx)
            .text_color(Self::on_wallpaper(cx).foreground)
            .relative()
            .items_center()
            .justify_center()
            .line_height(relative(Self::LEADING));
        let screen = match cx.try_global::<DesktopTheme>() {
            Some(theme) => screen.child(wallpaper.element(&theme.0)),
            None => screen,
        };
        // The same share of the height above and below keeps the column in the
        // middle, until the clock needs more than its share.
        let share = || div().flex_1().flex().flex_col().items_center();
        screen
            .children(picture)
            .child(share().child(Self::clock(clock)))
            .child(
                ScrollArea::down("login")
                    .hug()
                    .w(px(Self::COLUMN + 2.0 * Self::MARGIN))
                    .p(px(Self::MARGIN))
                    .items_center()
                    .children(column),
            )
            .child(share().min_h_0())
    }

    /// The colours of text that stands on the wallpaper itself. That is dark
    /// in every theme, so a light theme's dark text could not be read on it.
    #[must_use]
    pub fn on_wallpaper(cx: &App) -> Tokens {
        match cx.try_global::<DesktopTheme>() {
            Some(theme) if theme.0.scheme == Scheme::Light => Tokens::from_spec(&Theme::dark()),
            _ => Tokens::get(cx),
        }
    }

    /// The time, and the date under it.
    fn clock(clock: &Clock) -> Div {
        div()
            .flex_none()
            .flex()
            .flex_col()
            .items_center()
            .pt(px(Self::TOP))
            .child(
                div()
                    .text_size(Measure::text(64.0))
                    .font_weight(FontWeight::NORMAL)
                    .child(clock.time_label()),
            )
            .child(
                div()
                    .pt(px(Self::GAP))
                    .text_size(Measure::text(18.0))
                    .child(clock.date_label()),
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
            .text_size(Measure::text(20.0))
            .font_weight(FontWeight::MEDIUM)
            .pb(Measure::space(8.0) + px(Self::GAP))
            .child(name.into())
    }

    /// The line under the field, red when it reports a failure.
    #[must_use]
    pub fn status(cx: &App, text: impl Into<SharedString>, error: bool) -> Div {
        let t = Self::on_wallpaper(cx);
        let color = if error { t.destructive } else { t.foreground };
        div()
            .flex_none()
            .pt(Measure::space(8.0) + px(Self::GAP))
            .min_h(Measure::text(14.0) * Self::LEADING + Measure::space(8.0) + px(Self::GAP))
            .text_size(Measure::text(14.0))
            .text_center()
            .text_color(color)
            .child(text.into())
    }
}
