//! The icon thread: each cached icon, decoded once.

use std::{collections::HashSet, io::Cursor, path::Path, sync::Arc};

use crossbeam_channel::{Receiver, Sender};
use image::RgbaImage;

use super::super::Event;
use crate::{Themed, flatpak::Flatpak};

/// The biggest icon edge the store draws, in pixels.
pub(super) const ICON: u32 = 128;

pub(super) fn icon_loop(
    flatpak: &dyn Flatpak,
    icons: &Receiver<String>,
    events: &Sender<Event>,
    themed: Themed,
) {
    let themed = Arc::new(themed);
    if events.send(Event::Themed(themed.clone())).is_err() {
        return;
    }
    // Each file is decoded once; the app keeps the textures.
    let mut seen = HashSet::new();
    while let Ok(file) = icons.recv() {
        if !seen.insert(file.clone()) {
            continue;
        }
        // An installed app's own can be a drawing, as the theme's are.
        let drawing = Some(Path::new(&file));
        let drawing = drawing.filter(|path| path.extension().is_some_and(|end| end == "svg"));
        let drawing = themed.file(&file).map(AsRef::as_ref).or(drawing);
        let image = match drawing {
            Some(path) => derisk_icons::load(path, ICON),
            None => flatpak.read(&file).ok().and_then(|it| decode(&it, ICON)),
        };
        if events.send(Event::Icon { file, image }).is_err() {
            return;
        }
    }
}

/// The most pixels an icon may have across: a small file can claim to hold
/// a picture that fills the memory.
const MOST: u32 = 4096;

/// A picture, shrunk so that its longest side is `edge` pixels at most.
pub(super) fn decode(bytes: &[u8], edge: u32) -> Option<RgbaImage> {
    let mut reader = image::ImageReader::new(Cursor::new(bytes));
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MOST);
    limits.max_image_height = Some(MOST);
    reader.limits(limits);
    let image = reader.with_guessed_format().ok()?.decode().ok()?;
    Some(Picture::at_most(edge, image.into_rgba8()))
}

/// What is done to one before it is kept.
pub(super) struct Picture;

impl Picture {
    /// `image`, with its longest side `edge` pixels at most.
    pub(super) fn at_most(edge: u32, image: RgbaImage) -> RgbaImage {
        let longest = image.width().max(image.height());
        if longest <= edge {
            return image;
        }
        // The other side shrinks as much, and never to nothing.
        let side = |side: u32| (side * edge / longest).max(1);
        let (width, height) = (side(image.width()), side(image.height()));
        image::imageops::thumbnail(&image, width, height)
    }
}
