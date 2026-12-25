//! What size a wallpaper is decoded at, and where on the screen it lands.

use derisk_settings_model::Fit;
use mcsapi_canvas::Rect;

/// The most pixels a video frame has; bigger screens stretch it. 1080p
/// RGBA at 30 fps is already about 250 MB/s of texture upload.
const VIDEO_MAX_PIXELS: u32 = 1920 * 1080;

/// Where a `size` picture lands on `screen`; see [`Fit::place`].
#[must_use]
pub fn placement(fit: Fit, size: [usize; 2], screen: Rect) -> (Rect, Rect) {
    fit.place(size, screen)
}

/// The size to decode a `size` picture at for `fit` on a `screen`-pixel
/// screen: never larger than shown, nor than `max_side`.
#[must_use]
pub fn decode_size(fit: Fit, size: [u32; 2], screen: [u32; 2], max_side: u32) -> [u32; 2] {
    let (w, h) = (size[0].max(1) as f32, size[1].max(1) as f32);
    let (sw, sh) = (screen[0].max(1) as f32, screen[1].max(1) as f32);
    let shown = match fit {
        Fit::Fill => (sw / w).max(sh / h),
        Fit::Fit => (sw / w).min(sh / h),
        // Stretch distorts anyway, so match the larger screen ratio.
        Fit::Stretch => (sw / w).max(sh / h),
        Fit::Center | Fit::Tile => 1.0,
    };
    let limit = max_side as f32 / w.max(h);
    let scale = shown.min(limit).min(1.0);
    [
        ((w * scale).round() as u32).max(1),
        ((h * scale).round() as u32).max(1),
    ]
}

/// The video frame size for a `screen`-pixel screen: its shape, at most
/// [`VIDEO_MAX_PIXELS`], even sides.
#[must_use]
pub fn video_size(screen: [u32; 2]) -> [u32; 2] {
    let (w, h) = (screen[0].max(2) as f32, screen[1].max(2) as f32);
    let scale = (VIDEO_MAX_PIXELS as f32 / (w * h)).sqrt().min(1.0);
    let even = |v: f32| ((v * scale) as u32 / 2 * 2).max(2);
    [even(w), even(h)]
}
