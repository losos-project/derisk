//! Decoding an icon file into a picture.

use std::path::Path;

use derisk_sys::fs;
use image::RgbaImage;

/// Icons bigger than this are not decoded, so a stray wallpaper-sized file
/// named like an icon cannot stall a frame.
const MAX_BYTES: u64 = 4 << 20;

/// Decodes a PNG or SVG icon to at most `size` pixels square.
#[must_use]
pub fn load(path: &Path, size: u32) -> Option<RgbaImage> {
    if fs::metadata(path).ok()?.len() > MAX_BYTES {
        return None;
    }
    let bytes = fs::read(path).ok()?;
    if path.extension().is_some_and(|e| e == "svg") {
        let options = resvg::usvg::Options::default();
        let resolvers = resvg::usvg::Resolvers::default();
        let tree = resvg::usvg::Tree::from_data(&bytes, &options, &resolvers).ok()?;
        let s = tree.size();
        let scale = size as f32 / s.width().max(s.height());
        let w = ((s.width() * scale).round() as u32).max(1);
        let h = ((s.height() * scale).round() as u32).max(1);
        let mut pixmap = resvg::tiny_skia::Pixmap::new(w, h)?;
        resvg::render(
            &tree,
            resvg::tiny_skia::Transform::from_scale(scale, scale),
            &mut pixmap.as_mut(),
        );
        let straight = pixmap.pixels().iter().flat_map(|pixel| {
            let color = pixel.demultiply();
            [color.red(), color.green(), color.blue(), color.alpha()]
        });
        RgbaImage::from_raw(w, h, straight.collect())
    } else {
        let mut image = image::load_from_memory(&bytes).ok()?.into_rgba8();
        let (w, h) = (image.width(), image.height());
        if w > size || h > size {
            let scale = size as f32 / w.max(h) as f32;
            image = image::imageops::thumbnail(
                &image,
                ((w as f32 * scale).round() as u32).max(1),
                ((h as f32 * scale).round() as u32).max(1),
            );
        }
        Some(image)
    }
}
