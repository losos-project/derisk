//! The wallpaper the login screen is drawn over: a vertical gradient with a
//! soft glow of the accent and the derisk mark in the lower right corner,
//! the same as the shell's default wallpaper.

use gpui::{
    AnyElement, Bounds, FontWeight, IntoElement, ParentElement, Pixels, Styled, Window, canvas,
    div, point, px, rgb,
};
use mcsapi_theme::Theme;

use super::{arrival::colour, brush::Brush};

/// The default wallpaper.
#[derive(Clone, Copy, Debug)]
pub struct Wallpaper;

impl Wallpaper {
    /// How many faint circles stack to make the glow.
    const CIRCLES: u8 = 12;

    /// The wallpaper as an element under everything else.
    #[must_use]
    pub fn element(theme: &Theme) -> AnyElement {
        let accent = colour(theme.palette.accent);
        let ground = colour(theme.palette.background);
        let picture = canvas(
            |_, _, _| (),
            move |bounds, (), window, _| Self::paint(bounds, accent, window),
        )
        .absolute()
        .size_full();
        div()
            .absolute()
            .size_full()
            .child(picture)
            .child(
                div()
                    .absolute()
                    .right(px(46.0))
                    .bottom(px(38.0))
                    .size(px(36.0))
                    .rounded_full()
                    .bg(accent.opacity(0.35))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(22.0))
                    .font_weight(FontWeight::NORMAL)
                    .text_color(ground.opacity(0.9))
                    .child("d"),
            )
            .into_any_element()
    }

    fn paint(bounds: Bounds<Pixels>, accent: gpui::Hsla, window: &mut Window) {
        let mut brush = Brush::new(window);
        brush.gradient(bounds, rgb(0x0011_1827).into(), rgb(0x001e_1b4b).into());
        let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
        let glow = point(
            bounds.origin.x + px(w * (0.5 + 0.22)),
            bounds.origin.y + px(h * (0.5 + 0.18)),
        );
        for circle in 0..Self::CIRCLES {
            let radius = h * (0.55 - f32::from(circle) * 0.04);
            brush.disc(glow, radius, accent.opacity(0.012));
        }
    }
}
