//! The desktop background: the system's picture or derisk's gradient, a color,
//! a gradient, a picture, a slideshow, a looping video, or a web page.
//!
//! [`WallpaperPainter`] follows the Settings app's [`Wallpaper`] and paints
//! into the compositor's background pass. Pictures decode on a worker
//! thread with the `image` crate (PNG, JPEG, WebP), scaled down to what the
//! screen can show, and become one texture. Videos decode in an
//! `ffmpeg` child process (`$DERISK_FFMPEG`, else `ffmpeg` on `PATH`) that
//! writes raw RGBA frames already scaled and cropped to the screen; each
//! frame replaces the texture's pixels. Linking libav or GStreamer instead
//! would pull a large C dependency into the shell for what a pipe does.
//!
//! A video pauses by not reading: the pipe fills, ffmpeg blocks on its
//! write, and both sit idle until the wallpaper is visible again.
//!
//! A web page is drawn by Danube, the LosOS browser, in the same way:
//! `danube --background URL --size WxH --scale S` (`$DERISK_DANUBE`, else
//! `danube` on `PATH`) writes each frame the page renders to stdout as a
//! width and a height (u32, little-endian) and premultiplied RGBA pixels.
//! It has no window of its own and takes no input. A page is not paused
//! by not reading, since it would go on rendering frames nobody takes:
//! derisk writes `hide` on its stdin instead, and Danube stops painting
//! it and pauses its animations and media until `show`.
//!
//! What fails to load falls back to derisk's gradient, logged once.

use derisk_settings_model::{Fit, Wallpaper, WallpaperKind};
use mcsapi::Geometry;
use mcsapi_canvas::{Rect, TextureHandle};

mod fit;
mod logo;
mod moving;
mod paint;
mod picture;
mod shades;
mod slideshow;
mod source;
mod video;
mod web;

pub use fit::{decode_size, placement, video_size};
pub use slideshow::{shuffled, slideshow_files};
pub use video::{VIDEO_FPS, ffmpeg_args};
pub use web::danube_args;

use source::Source;

/// Whether the wallpaper is worth animating this frame.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Visibility {
    /// A window covers the whole work area.
    pub covered: bool,
    /// Low power mode is on.
    pub low_power: bool,
    /// Motion is reduced (no slideshow cross-fades).
    pub reduce_motion: bool,
}

/// Whether one window covers all of `area`, so nothing of the desktop
/// background shows. Tiled windows with gaps between them never do.
pub fn covered(area: Geometry, frames: impl IntoIterator<Item = Geometry>) -> bool {
    frames.into_iter().any(|f| {
        f.loc.x <= area.loc.x
            && f.loc.y <= area.loc.y
            && f.loc.x + f.size.w >= area.loc.x + area.size.w
            && f.loc.y + f.size.h >= area.loc.y + area.size.h
    })
}

/// What the lock screen shows: its own picture, filling the screen, or
/// derisk's gradient when none is set. It is a second painter beside the
/// desktop's, so locking never reloads the desktop's video or slideshow.
#[must_use]
pub fn lock_screen(c: &Wallpaper) -> Wallpaper {
    if c.lock_screen.as_os_str().is_empty() {
        return Wallpaper::default();
    }
    Wallpaper {
        kind: WallpaperKind::Image,
        path: c.lock_screen.clone(),
        fit: Fit::Fill,
        ..Wallpaper::default()
    }
}

/// Paints the configured wallpaper.
pub struct WallpaperPainter {
    config: Wallpaper,
    /// Screen size in pixels the source was loaded for.
    loaded_for: Option<[u32; 2]>,
    source: Source,
    /// The system's logo, which derisk's gradient shows.
    logo: Option<TextureHandle>,
    /// Whether the gradient shows it: not in place of a wallpaper of a
    /// person's own that is still loading or failed to.
    with_logo: bool,
    /// What the logo stays clear of: the buttons at a screen's bottom edge.
    clear_of: Option<Rect>,
}

impl Default for WallpaperPainter {
    fn default() -> Self {
        Self {
            config: Wallpaper::default().shown(),
            loaded_for: None,
            source: Source::Plain,
            logo: None,
            with_logo: true,
            clear_of: None,
        }
    }
}

impl WallpaperPainter {
    /// Follows new settings; reloads only when the wallpaper changed.
    pub fn configure(&mut self, config: &Wallpaper) {
        self.with_logo = config.has_logo();
        let config = config.shown();
        if config != self.config {
            self.config = config;
            self.loaded_for = None;
        }
    }

    /// Keeps the logo above `buttons`, at the bottom edge of their screen.
    pub fn stay_clear_of(&mut self, buttons: Option<Rect>) {
        self.clear_of = buttons;
    }

    /// The wallpaper being shown.
    #[must_use]
    pub fn config(&self) -> &Wallpaper {
        &self.config
    }

    /// Whether a video is playing (not paused, not failed).
    #[must_use]
    pub fn is_playing(&self) -> bool {
        matches!(&self.source, Source::Video(v) if v.next_at.is_some())
    }
}
