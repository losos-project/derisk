//! What the bar draws with: its colours and sizes, from the desktop
//! theme.

use gpui::{
    App, Div, Hsla, InteractiveElement as _, ParentElement as _, Rgba, Role, SharedString,
    Stateful, Styled as _, div, px,
};
use mcsapi_components_gpui::{Measure, Tokens};
use mcsapi_theme::Color;

use derisk_gpui_kit::{say::Named, theme::DesktopTheme};
use derisk_nearest::Nearest as _;

/// The bar's colours, font and height at one moment.
#[derive(Clone)]
pub struct Look {
    /// The bar's fill: the surface colour while a window has focus, since
    /// windows draw no title bars, else the background; or what is seen of
    /// it over the wallpaper.
    pub fill: Hsla,
    /// Text and icons: the theme's text colour, or as far towards black or
    /// white as it takes to be read on the fill.
    pub ink: Hsla,
    /// The focused window's title.
    pub strong: Hsla,
    /// A scroll bar, and the edge of a field.
    pub quiet: Hsla,
    /// Text on a button.
    pub button: Hsla,
    /// The accent: the agent's chip, the keyboard button, rings.
    pub accent: Hsla,
    /// A card's button.
    pub menu: Hsla,
    /// A button under the pointer, or one whose menu is open.
    pub hover: Hsla,
    /// How far a bar is filled.
    pub filled: Hsla,
    /// The interface font.
    pub font: SharedString,
    /// Text size.
    pub size: f32,
    /// How tall the bar is.
    pub height: f32,
}

impl Look {
    /// How far out the bar that scrolls a row is, for it to be at the very
    /// bottom, under the buttons.
    pub const BAR: f32 = 4.0;
    /// How much what is read has to stand out: WCAG 2's ratio for text.
    const CONTRAST: f32 = 4.5;

    /// The look for a bar `height` tall, with a window focused or not.
    pub fn new(focused: bool, height: f32, cx: &App) -> Self {
        let theme = cx
            .try_global::<DesktopTheme>()
            .map_or_default(|theme| theme.0.clone());
        let palette = theme.palette;
        let t = Tokens::get(cx);
        let fill = if focused {
            palette.surface
        } else {
            palette.background
        };
        Self {
            fill: Self::hsla(fill),
            ink: Self::readable(Self::hsla(palette.foreground), fill),
            strong: t.foreground,
            quiet: t.muted_foreground,
            button: t.foreground,
            accent: Self::hsla(palette.accent),
            menu: t.secondary,
            hover: t.hover,
            filled: t.primary.opacity(0.45),
            font: theme.fonts.sans.into(),
            size: theme.fonts.size,
            height,
        }
    }

    /// A theme colour as GPUI's.
    pub fn hsla(color: Color) -> Hsla {
        let [r, g, b, a] = color.to_f32();
        Rgba { r, g, b, a }.into()
    }

    /// The look on a bar that is `seen` in this colour, as one is that the
    /// wallpaper shows through. It is painted in that colour as well, which
    /// the session leaves out, for the edges of letters to fade into it.
    #[must_use]
    pub fn over(mut self, seen: Color) -> Self {
        self.fill = Self::hsla(seen);
        for ink in [&mut self.ink, &mut self.strong] {
            *ink = Self::readable(*ink, seen);
        }
        self
    }

    /// `ink`, or as far towards black or white as it takes to be read on
    /// `ground`.
    fn readable(ink: Hsla, ground: Color) -> Hsla {
        Self::hsla(Self::color(ink).legible_on(ground, Self::CONTRAST))
    }

    /// A GPUI colour as the theme's.
    pub fn color(color: Hsla) -> Color {
        let Rgba { r, g, b, a } = color.into();
        let [r, g, b, a] = [r, g, b, a].map(|part| (part * 255.0).round().nearest());
        Color::rgba(r, g, b, a)
    }

    /// What an app says about itself: the ink, a fifth of the way to the
    /// fill. No other text is gray, except what is disabled and a field's hint.
    pub fn dim(&self) -> Hsla {
        let (ink, fill) = (Rgba::from(self.ink), Rgba::from(self.fill));
        let toward = |a: f32, b: f32| a + (b - a) * 0.2;
        Rgba {
            r: toward(ink.r, fill.r),
            g: toward(ink.g, fill.g),
            b: toward(ink.b, fill.b),
            a: ink.a,
        }
        .into()
    }

    /// A button on a card that says `label`, filled with `fill`.
    pub fn press(label: &'static str, fill: Hsla) -> Stateful<Div> {
        div()
            .id(label)
            .named(Role::Button, label)
            .flex_none()
            .h(px(18.0))
            .px(Measure::space(4.0))
            .flex()
            .items_center()
            .rounded(px(2.0))
            .bg(fill)
            .child(label)
    }

    /// Text on the accent: black or white, whichever reads better.
    pub fn on_accent(&self) -> Hsla {
        let Rgba { r, g, b, .. } = Rgba::from(self.accent);
        // Rec. 709 luma, near enough for picking between two colours.
        let bright = 0.2126 * r + 0.7152 * g + 0.0722 * b > 140.0 / 255.0;
        if bright { gpui::black() } else { gpui::white() }
    }

    /// The side of the focused window's icon: seven tenths of the room the
    /// bar leaves between its two pixels of padding.
    pub fn app_icon(&self) -> f32 {
        ((self.height - 4.0) * 0.7).round()
    }

    /// The side of a tray icon.
    pub fn tray(&self) -> f32 {
        (self.height * 0.6).round()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ink_stands_out_whatever_shows_through() {
        let white = Look::hsla(Color::WHITE);
        for seen in [Color::BLACK, Color::WHITE, Color::rgb(120, 130, 140)] {
            let ink = Look::color(Look::readable(white, seen));
            assert!(ink.contrast(seen) >= 4.4, "{ink} on {seen}");
        }
        // It is the theme's as long as that will do.
        assert_eq!(Look::readable(white, Color::rgb(30, 30, 40)), white);
    }
}
