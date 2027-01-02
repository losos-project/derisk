//! The wallpaper the login screen is drawn over: the same as the shell's
//! default wallpaper. That is a vertical gradient with a soft glow of the
//! accent and the system's logo in the lower right corner, or the picture the
//! system brings.

use derisk_branding::Branding;
use gpui::{
    AnyElement, Bounds, Hsla, IntoElement, ObjectFit, ParentElement, Pixels, Styled,
    StyledImage as _, Window, canvas, div, img, point, px, rgb,
};
use mcsapi_theme::Theme;

use super::{arrival::colour, brush::Brush, logo::Logo};

/// The default wallpaper.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Wallpaper {
    /// With the system's logo in its corner.
    #[default]
    Logo,
    /// Without it: in the session of a person who picked another wallpaper.
    Plain,
}

impl Wallpaper {
    /// How many faint circles stack to make the glow.
    const CIRCLES: u8 = 12;

    /// The wallpaper as an element under everything else.
    #[must_use]
    pub fn element(self, theme: &Theme) -> AnyElement {
        let accent = colour(theme.palette.accent);
        let ground = colour(theme.palette.background);
        let gradient = canvas(
            |_, _, _| (),
            move |bounds, (), window, cx| {
                Self::paint(bounds, accent, window);
                if self == Self::Logo {
                    Logo::paint(bounds, [accent, ground], window, cx);
                }
            },
        )
        .absolute()
        .size_full();
        // Over the gradient, which shows where the file is missing.
        let picture = Branding::system().wallpaper().map(|file| {
            img(file.to_owned())
                .absolute()
                .size_full()
                .object_fit(ObjectFit::Cover)
        });
        div()
            .absolute()
            .size_full()
            .child(gradient)
            .children(picture)
            .into_any_element()
    }

    fn paint(bounds: Bounds<Pixels>, accent: Hsla, window: &mut Window) {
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
