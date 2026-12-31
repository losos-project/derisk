//! What colours the wallpaper has where, for what is drawn over it to stand
//! out.

use derisk_nearest::Nearest;
use derisk_settings_model::WallpaperKind;
use mcsapi_canvas::{Color32, Image, Pos2, Rect, TextureHandle};

use super::{Fit, WallpaperPainter, placement, source::Source};

/// A picture's colours, read at a grid of points.
pub(super) struct Shades(Vec<Color32>);

impl Shades {
    /// How many points across, and down.
    const SIDE: u16 = 96;

    /// The colours of `image`, premultiplied as it is.
    pub(super) fn of(image: &Image) -> Self {
        let [width, height] = image.size();
        let (pixels, _) = image.rgba().as_chunks::<4>();
        let side = usize::from(Self::SIDE);
        let middle = |cell: usize, whole: usize| (cell * 2 + 1) * whole / (side * 2);
        let points = (0..side).flat_map(|y| (0..side).map(move |x| (x, y)));
        Self(
            points
                .map(|(x, y)| {
                    let at = middle(y, height) * width + middle(x, width);
                    let [r, g, b, a] = pixels.get(at).copied().unwrap_or_default();
                    Color32::from_rgba_premultiplied(r, g, b, a)
                })
                .collect(),
        )
    }

    /// The colour at `uv`, where a tiled picture repeats.
    fn at(&self, uv: Pos2) -> Color32 {
        let cell = |part: f32| -> usize {
            let cell: usize = (part.rem_euclid(1.0) * f32::from(Self::SIDE))
                .floor()
                .nearest();
            cell.min(usize::from(Self::SIDE) - 1)
        };
        let at = cell(uv.y) * usize::from(Self::SIDE) + cell(uv.x);
        self.0.get(at).copied().unwrap_or_default()
    }
}

impl WallpaperPainter {
    /// derisk's gradient, from the top of the screen to the bottom.
    pub const GRADIENT: [Color32; 2] =
        [Color32::from_rgb(17, 24, 39), Color32::from_rgb(30, 27, 75)];

    /// The wallpaper's average colour in `area` of the `screen`.
    #[must_use]
    pub fn under(&self, area: Rect, screen: Rect) -> Color32 {
        const ACROSS: u8 = 64;
        const DOWN: u8 = 3;
        let mut sum = [0_u32; 3];
        for y in 0..DOWN {
            for x in 0..ACROSS {
                let part = |cell: u8, cells: u8| (f32::from(cell) + 0.5) / f32::from(cells);
                let point = Pos2::new(
                    area.left() + area.width() * part(x, ACROSS),
                    area.top() + area.height() * part(y, DOWN),
                );
                let color = self.at(point, screen);
                for (sum, part) in sum.iter_mut().zip([color.r(), color.g(), color.b()]) {
                    *sum += u32::from(part);
                }
            }
        }
        let points = u32::from(ACROSS) * u32::from(DOWN);
        let [r, g, b] = sum.map(|sum| (sum / points).nearest());
        Color32::from_rgb(r, g, b)
    }

    /// The wallpaper's colour at one point.
    fn at(&self, point: Pos2, screen: Rect) -> Color32 {
        let c = &self.config;
        let (shades, fit, size) = match &self.source {
            Source::Picture(picture) | Source::Slideshow { picture, .. } => (
                picture.shades.as_ref(),
                c.fit,
                picture.texture.as_ref().map(TextureHandle::size),
            ),
            // They are made for this screen, bars and all.
            Source::Video(video) => (video.frame.shades(), Fit::Stretch, Some([1, 1])),
            Source::Web(page) => (page.frame.shades(), Fit::Stretch, Some([1, 1])),
            Source::Plain | Source::Failed => (None, c.fit, None),
        };
        let (Some(shades), Some(size)) = (shades, size) else {
            return self.plain(point, screen);
        };
        let (rect, uv) = placement(fit, size, screen);
        if !rect.contains(point) {
            return c.color.color();
        }
        let across = (point.x - rect.left()) / rect.width();
        let down = (point.y - rect.top()) / rect.height();
        let color = shades.at(Pos2::new(
            uv.left() + uv.width() * across,
            uv.top() + uv.height() * down,
        ));
        Self::blend(color, c.color.color())
    }

    /// The colour at a point when no picture shows.
    fn plain(&self, point: Pos2, screen: Rect) -> Color32 {
        let c = &self.config;
        let [top, bottom] = match c.kind {
            WallpaperKind::Color => return c.color.color(),
            WallpaperKind::Gradient => [c.color.color(), c.color2.color()],
            _ => Self::GRADIENT,
        };
        let down = ((point.y - screen.top()) / screen.height()).clamp(0.0, 1.0);
        Self::blend(bottom.gamma_multiply(down), top)
    }

    /// `over`, premultiplied, on `under`, as they show on screen.
    #[must_use]
    pub fn blend(over: Color32, under: Color32) -> Color32 {
        let through = 255 - u16::from(over.a());
        let part = |over: u8, under: u8| {
            let sum = u16::from(over) + (u16::from(under) * through + 127) / 255;
            sum.nearest()
        };
        Color32::from_rgb(
            part(over.r(), under.r()),
            part(over.g(), under.g()),
            part(over.b(), under.b()),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use derisk_settings_model::{Rgb, Wallpaper};
    use mcsapi_canvas::Vec2;

    /// The colours of a picture whose top half is white, the rest black.
    fn halves() -> Shades {
        let mut rgba = vec![255; 200 * 100 * 4];
        rgba.extend([0, 0, 0, 255].repeat(200 * 100));
        Shades::of(&Image::new([200, 200], rgba).unwrap())
    }

    #[test]
    fn a_picture_is_read_where_it_shows() {
        let shades = halves();
        assert_eq!(shades.at(Pos2::new(0.5, 0.1)), Color32::WHITE);
        assert_eq!(shades.at(Pos2::new(0.5, 0.9)), Color32::BLACK);
        // Tiles repeat, and the last edge is still in the picture.
        assert_eq!(shades.at(Pos2::new(0.5, 1.1)), Color32::WHITE);
        assert_eq!(shades.at(Pos2::new(0.999_999, 0.999_999)), Color32::BLACK);
    }

    #[test]
    fn plain_wallpapers_are_known_without_a_picture() {
        let screen = Rect::from_min_size(Pos2::new(0.0, 0.0), Vec2::new(1000.0, 1000.0));
        let bar = |top: f32| Rect::from_min_size(Pos2::new(0.0, top), Vec2::new(1000.0, 30.0));
        let mut wallpaper = WallpaperPainter::default();
        assert_eq!(wallpaper.under(bar(0.0), screen).r(), 17);
        wallpaper.configure(&Wallpaper {
            kind: WallpaperKind::Gradient,
            color: Rgb(255, 255, 255),
            color2: Rgb(0, 0, 0),
            ..Wallpaper::default()
        });
        assert!(wallpaper.under(bar(0.0), screen).r() > 245);
        assert!(wallpaper.under(bar(970.0), screen).r() < 10);
    }

    #[test]
    fn half_a_colour_lets_half_of_the_other_through() {
        let over = Color32::BLACK.gamma_multiply(0.5);
        let seen = WallpaperPainter::blend(over, Color32::WHITE);
        assert!((126..=129).contains(&seen.r()), "{seen:?}");
    }
}
