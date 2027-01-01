//! Wallpaper thumbnails, made off the window's thread once each.

use std::{collections::HashMap, path::Path, path::PathBuf, sync::Arc};

use derisk_settings_model::{Thumbnail, thumbnail_rgba};
use gpui::{Context, RenderImage};
use image::{Frame, RgbaImage};

use super::SettingsWindow;

/// Where a thumbnail is.
#[derive(Clone)]
pub(super) enum Thumb {
    Loading,
    /// The picture.
    Ready(Arc<RenderImage>),
    Failed,
}

/// The thumbnails asked for so far.
#[derive(Default)]
pub(super) struct Thumbs {
    made: HashMap<PathBuf, Thumb>,
}

impl Thumbs {
    /// The picture GPUI draws, which wants its pixels blue first.
    pub(super) fn render(thumb: Thumbnail) -> Option<Thumb> {
        let mut bgra = thumb.rgba;
        let (pixels, _) = bgra.as_chunks_mut::<4>();
        for pixel in pixels {
            pixel.swap(0, 2);
        }
        let [width, height] = thumb.size;
        let image = RgbaImage::from_raw(
            u32::try_from(width).ok()?,
            u32::try_from(height).ok()?,
            bgra,
        )?;
        let picture = RenderImage::new(vec![Frame::new(image)]);
        Some(Thumb::Ready(Arc::new(picture)))
    }
}

impl SettingsWindow {
    /// The thumbnail of `path`; starts making it the first time asked.
    pub(super) fn thumb(&mut self, path: &Path, cx: &mut Context<Self>) -> Thumb {
        if let Some(thumb) = self.thumbs.made.get(path) {
            return thumb.clone();
        }
        self.thumbs.made.insert(path.to_owned(), Thumb::Loading);
        let path = path.to_owned();
        cx.spawn(async move |this, cx| {
            let asked = path.clone();
            let made = cx
                .background_executor()
                .spawn(async move { thumbnail_rgba(&asked).and_then(Thumbs::render) })
                .await;
            this.update(cx, |this, cx| {
                this.thumbs.made.insert(path, made.unwrap_or(Thumb::Failed));
                cx.notify();
            })
            .ok();
        })
        .detach();
        Thumb::Loading
    }
}
