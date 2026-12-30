//! The icon thread: each cached icon, decoded once.

use std::{collections::HashSet, io::Cursor};

use crossbeam_channel::{Receiver, Sender};
use image::RgbaImage;

use super::{super::Event, Found};
use crate::flatpak::{self, Flatpak, REMOTE};

/// The biggest icon edge the store draws, in pixels.
const ICON: u32 = 128;

pub(super) fn icon_loop(
    flatpak: &dyn Flatpak,
    icons: &Receiver<(String, u32)>,
    events: &Sender<Event>,
    found: &Found,
) {
    // Each file is decoded once; the app keeps the textures.
    let mut seen = HashSet::new();
    while let Ok((file, size)) = icons.recv() {
        if !seen.insert(file.clone()) {
            continue;
        }
        let installation = found.lock().ok().and_then(|f| f.clone());
        let image = installation.and_then(|installation| {
            let path = flatpak::icon_path(&installation, REMOTE, &file, size);
            decode(&flatpak.read(&path).ok()?)
        });
        if events.send(Event::Icon { file, image }).is_err() {
            return;
        }
    }
}

/// The most pixels an icon may have across: a small file can claim to hold
/// a picture that fills the memory.
const MOST: u32 = 4096;

/// An icon, shrunk to at most [`ICON`] pixels square.
pub(super) fn decode(bytes: &[u8]) -> Option<RgbaImage> {
    let mut reader = image::ImageReader::new(Cursor::new(bytes));
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MOST);
    limits.max_image_height = Some(MOST);
    reader.limits(limits);
    let mut image = reader
        .with_guessed_format()
        .ok()?
        .decode()
        .ok()?
        .into_rgba8();
    if image.width() > ICON || image.height() > ICON {
        image = image::imageops::thumbnail(&image, ICON, ICON);
    }
    Some(image)
}
