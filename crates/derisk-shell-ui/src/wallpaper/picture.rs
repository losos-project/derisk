//! Pictures: decoded on a worker thread, and cross-faded when one follows
//! another.

use std::{
    path::PathBuf,
    sync::mpsc::{Receiver, TryRecvError, sync_channel},
    time::{Duration, Instant},
};

use derisk_settings_model::{Fit, Wallpaper};
use mcsapi_canvas::{Color32, Filter, Image, Painter, Rect, TextureHandle};

use super::{
    fit::{decode_size, placement},
    shades::Shades,
};

/// The longest side of a picture, which every graphics card can take.
const MAX_SIDE: u32 = 8192;

/// How long slideshow pictures cross-fade.
const FADE: Duration = Duration::from_millis(800);

type Decoded = Result<(Image, Shades), String>;

/// Decodes a picture on a worker thread.
pub(super) fn load_picture(path: PathBuf, fit: Fit, screen: [u32; 2]) -> Receiver<Decoded> {
    let (tx, rx) = sync_channel(1);
    std::thread::spawn(move || {
        let decoded = (|| {
            let image = image::ImageReader::open(&path)
                .map_err(|e| e.to_string())?
                .with_guessed_format()
                .map_err(|e| e.to_string())?
                .decode()
                .map_err(|e| e.to_string())?;
            let [w, h] = decode_size(fit, [image.width(), image.height()], screen, MAX_SIDE);
            let image = if [w, h] == [image.width(), image.height()] {
                image.into_rgba8()
            } else {
                image
                    .resize_exact(w, h, image::imageops::FilterType::Triangle)
                    .into_rgba8()
            };
            Image::from_unmultiplied([w as usize, h as usize], image.into_raw())
                .map(|image| {
                    let shades = Shades::of(&image);
                    (image, shades)
                })
                .ok_or_else(|| "not all of it is there".to_owned())
        })();
        let _ = tx.send(decoded.map_err(|e: String| format!("{}: {e}", path.display())));
    });
    rx
}

/// How a picture is drawn for `fit`: tiles repeat.
fn filter(fit: Fit) -> Filter {
    if fit == Fit::Tile {
        Filter::Tiled
    } else {
        Filter::Smooth
    }
}

/// A picture being decoded or shown.
#[derive(Default)]
pub(super) struct Picture {
    pub(super) pending: Option<Receiver<Decoded>>,
    pub(super) texture: Option<TextureHandle>,
    /// The colours of the picture in `texture`.
    pub(super) shades: Option<Shades>,
    /// The picture before, fading out under this one.
    pub(super) previous: Option<TextureHandle>,
    pub(super) shown_at: Option<Instant>,
}

impl Picture {
    /// Takes a finished decode; returns an error to log.
    pub(super) fn poll(&mut self, painter: &Painter, fit: Fit) -> Option<String> {
        if self.shown_at.is_some_and(|at| at.elapsed() >= FADE) {
            self.previous = None;
        }
        let rx = self.pending.as_ref()?;
        let decoded = match rx.try_recv() {
            Ok(decoded) => decoded,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Err("the decoder stopped".to_owned()),
        };
        self.pending = None;
        match decoded {
            Ok((image, shades)) => {
                self.shades = Some(shades);
                let texture = painter.canvas().load_texture(image, filter(fit));
                self.previous = self.texture.replace(texture);
                self.shown_at = Some(Instant::now());
                None
            }
            Err(e) => Some(e),
        }
    }
}

pub(super) fn draw_picture(
    painter: &Painter,
    screens: &[Rect],
    picture: &Picture,
    c: &Wallpaper,
    reduce_motion: bool,
    fallback: &dyn Fn(&Painter, Rect),
) {
    let Some(texture) = &picture.texture else {
        // Still decoding: the default instead of a black flash.
        return screens.iter().for_each(|screen| fallback(painter, *screen));
    };
    let fade = picture
        .shown_at
        .map_or(1.0, |at| at.elapsed().as_secs_f32() / FADE.as_secs_f32())
        .min(1.0);
    let fading = picture.previous.is_some() && fade < 1.0 && !reduce_motion;
    let alpha = if fading { fade } else { 1.0 };
    for &screen in screens {
        if c.fit != Fit::Fill && c.fit != Fit::Stretch && c.fit != Fit::Tile {
            painter.rect_filled(screen, 0, c.color.color());
        }
        if fading && let Some(previous) = &picture.previous {
            let (rect, uv) = placement(c.fit, previous.size(), screen);
            painter.image(previous.id(), rect, uv, Color32::WHITE);
            painter.canvas().request_repaint();
        }
        let (rect, uv) = placement(c.fit, texture.size(), screen);
        painter.image(texture.id(), rect, uv, Color32::WHITE.gamma_multiply(alpha));
    }
}
