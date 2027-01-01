//! What the wallpaper is painted from, and loading it.

use derisk_words::t;
use std::{path::PathBuf, time::Instant};

use derisk_nearest::Nearest;
use derisk_settings_model::WallpaperKind;
use mcsapi_canvas::Painter;

use super::{
    WallpaperPainter,
    fit::video_size,
    picture::{Picture, load_picture},
    slideshow::{interval, shuffled, slideshow_files},
    video::Video,
    web::Page,
};

/// What the painter paints from.
pub(super) enum Source {
    Plain,
    Picture(Picture),
    Slideshow {
        files: Vec<PathBuf>,
        order: Vec<usize>,
        index: usize,
        next_change: Instant,
        picture: Picture,
    },
    Video(Video),
    Web(Page),
    /// Loading failed; the default shows until the settings change.
    Failed,
}

impl WallpaperPainter {
    pub(super) fn fail(&mut self, error: &str) {
        tracing::warn!("wallpaper: {error}");
        self.source = Source::Failed;
    }

    pub(super) fn load(&mut self, painter: &Painter, screen: [u32; 2]) {
        let c = &self.config;
        let missing = c.path.as_os_str().is_empty() || !c.path.exists();
        self.source = match c.kind {
            WallpaperKind::Default | WallpaperKind::Color | WallpaperKind::Gradient => {
                Source::Plain
            }
            WallpaperKind::Web if c.url.is_empty() => return self.fail(t!("no address given")),
            WallpaperKind::Web => {
                let ppp = painter.canvas().scale();
                let points = screen.map(|side| {
                    let side: f32 = side.nearest();
                    (side / ppp).round().nearest()
                });
                match Page::spawn(&c.url, points, ppp, painter.canvas()) {
                    Ok(page) => Source::Web(page),
                    Err(e) => return self.fail(&e),
                }
            }
            _ if missing => {
                let error = if c.path.as_os_str().is_empty() {
                    t!("no file chosen").to_owned()
                } else {
                    t!("%{path} does not exist", path = c.path.display())
                };
                return self.fail(&error);
            }
            WallpaperKind::Image => Source::Picture(Picture {
                pending: Some(load_picture(c.path.clone(), c.fit, screen)),
                ..Picture::default()
            }),
            WallpaperKind::Slideshow => {
                let files = slideshow_files(&c.path);
                if files.is_empty() {
                    return self.fail(&t!("no pictures in %{path}", path = c.path.display()));
                }
                let order = if c.shuffle {
                    let seed = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map_or(1, |since| since.as_nanos().nearest());
                    shuffled(files.len(), seed)
                } else {
                    (0..files.len()).collect()
                };
                let first = files[order[0]].clone();
                Source::Slideshow {
                    files,
                    order,
                    index: 0,
                    next_change: Instant::now() + interval(c),
                    picture: Picture {
                        pending: Some(load_picture(first, c.fit, screen)),
                        ..Picture::default()
                    },
                }
            }
            WallpaperKind::Video => {
                match Video::spawn(&c.path, video_size(screen), c.fit, c.color) {
                    Ok(video) => Source::Video(video),
                    Err(e) => return self.fail(&e),
                }
            }
        };
    }
}
