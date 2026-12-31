//! Decoding an icon file into a picture.

use std::path::Path;

use derisk_nearest::Nearest;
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
    let svg = path.extension().is_some_and(|e| e == "svg");
    decode(&fs::read(path).ok()?, svg, size)
}

/// Decodes the bytes of a PNG or, when `svg` says so, an SVG icon to at most
/// `size` pixels square.
#[must_use]
pub fn decode(bytes: &[u8], svg: bool, size: u32) -> Option<RgbaImage> {
    if !svg {
        return Some(shrink(image::load_from_memory(bytes).ok()?.into(), size));
    }
    let options = resvg::usvg::Options::default();
    let resolvers = resvg::usvg::Resolvers::default();
    let tree = resvg::usvg::Tree::from_data(bytes, &options, &resolvers).ok()?;
    let (width, height) = (tree.size().width(), tree.size().height());
    let size: f32 = size.nearest();
    let scale = size / width.max(height);
    let (w, h) = (scaled(width, scale), scaled(height, scale));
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
}

/// `image`, made smaller if it is more than `size` pixels wide or high.
#[must_use]
pub fn shrink(image: RgbaImage, size: u32) -> RgbaImage {
    let (w, h) = (image.width(), image.height());
    if w <= size && h <= size {
        return image;
    }
    let (size, width, height): (f32, f32, f32) = (size.nearest(), w.nearest(), h.nearest());
    let scale = size / width.max(height);
    image::imageops::thumbnail(&image, scaled(width, scale), scaled(height, scale))
}

/// `side` times `scale` in whole pixels, at least one.
fn scaled(side: f32, scale: f32) -> u32 {
    let pixels: u32 = (side * scale).round().nearest();
    pixels.max(1)
}
