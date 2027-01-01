//! A font in which every letter is as wide as any other, and is known by
//! its glyph.

use std::borrow::Cow;

use gpui::{
    Bounds, DevicePixels, Font, FontId, FontMetrics, FontRun, GlyphId, LineLayout, NoopTextSystem,
    Pixels, PlatformTextSystem, RenderGlyphParams, Result, ShapedGlyph, ShapedRun, Size,
    TextRenderingMode, point, px, size,
};

/// The one font there is.
pub(super) struct Letters;

impl Letters {
    /// How wide a letter is, of its size.
    const fn width() -> f32 {
        0.5
    }

    /// The letter that `glyph` is.
    pub(super) fn of(glyph: GlyphId) -> Option<char> {
        char::from_u32(glyph.0)
    }
}

impl PlatformTextSystem for Letters {
    fn add_fonts(&self, _: Vec<Cow<'static, [u8]>>) -> Result<()> {
        Ok(())
    }

    fn all_font_names(&self) -> Vec<String> {
        Vec::new()
    }

    fn font_id(&self, font: &Font) -> Result<FontId> {
        NoopTextSystem.font_id(font)
    }

    fn font_metrics(&self, font: FontId) -> FontMetrics {
        NoopTextSystem.font_metrics(font)
    }

    fn typographic_bounds(&self, font: FontId, glyph: GlyphId) -> Result<Bounds<f32>> {
        NoopTextSystem.typographic_bounds(font, glyph)
    }

    fn advance(&self, font: FontId, _: GlyphId) -> Result<Size<f32>> {
        NoopTextSystem.advance(font, GlyphId(1))
    }

    fn glyph_for_char(&self, _: FontId, letter: char) -> Option<GlyphId> {
        Some(GlyphId(letter.into()))
    }

    /// As wide as its letter, so that two that touch are in one word.
    fn glyph_raster_bounds(&self, glyph: &RenderGlyphParams) -> Result<Bounds<DevicePixels>> {
        let high = glyph.font_size.scale(glyph.scale_factor);
        let side = size(high * Self::width(), high).map(DevicePixels::from);
        // It stands on its line, as letters do.
        let top = point(0.into(), DevicePixels(-side.height.0));
        Ok(Bounds::new(top, side))
    }

    fn rasterize_glyph(
        &self,
        _: &RenderGlyphParams,
        bounds: Bounds<DevicePixels>,
    ) -> Result<(Size<DevicePixels>, Vec<u8>)> {
        Ok((bounds.size, Vec::new()))
    }

    fn layout_line(&self, text: &str, font_size: Pixels, _: &[FontRun]) -> LineLayout {
        let mut end = px(0.0);
        let glyphs = text.char_indices().map(|(index, letter)| {
            let position = point(end, px(0.0));
            end += font_size * Self::width();
            ShapedGlyph {
                id: GlyphId(letter.into()),
                position,
                index,
                is_emoji: false,
            }
        });
        let run = ShapedRun {
            font_id: FontId(1),
            glyphs: glyphs.collect(),
        };
        LineLayout {
            font_size,
            width: end,
            ascent: font_size,
            descent: font_size * 0.2,
            runs: vec![run],
            len: text.len(),
        }
    }

    fn recommended_rendering_mode(&self, _: FontId, _: Pixels) -> TextRenderingMode {
        TextRenderingMode::Grayscale
    }
}
