//! What size a wallpaper is decoded at, and where on the screen it lands.

use derisk_nearest::Nearest;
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
    let [width, height]: [f32; 2] = size.map(|side| side.max(1).nearest());
    let [across, down]: [f32; 2] = screen.map(|side| side.max(1).nearest());
    let shown = match fit {
        // Stretch distorts anyway, so it matches the larger screen ratio.
        Fit::Fill | Fit::Stretch => (across / width).max(down / height),
        Fit::Fit => (across / width).min(down / height),
        Fit::Center | Fit::Tile => 1.0,
    };
    let most: f32 = max_side.nearest();
    let scale = shown.min(most / width.max(height)).min(1.0);
    [width, height].map(|side| {
        let shrunk: u32 = (side * scale).round().nearest();
        shrunk.max(1)
    })
}

/// The video frame size for a `screen`-pixel screen: its shape, at most
/// [`VIDEO_MAX_PIXELS`], even sides.
#[must_use]
pub fn video_size(screen: [u32; 2]) -> [u32; 2] {
    let [width, height]: [f32; 2] = screen.map(|side| side.max(2).nearest());
    let most: f32 = VIDEO_MAX_PIXELS.nearest();
    let scale = (most / (width * height)).sqrt().min(1.0);
    [width, height].map(|side| {
        let side: u32 = (side * scale).nearest();
        (side / 2 * 2).max(2)
    })
}
