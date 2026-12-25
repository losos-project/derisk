//! The icon thread: each cached icon, decoded once.

use std::collections::HashSet;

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

/// A PNG icon, shrunk to at most [`ICON`] pixels square.
fn decode(bytes: &[u8]) -> Option<RgbaImage> {
    let mut image = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
        .ok()?
        .into_rgba8();
    if image.width() > ICON || image.height() > ICON {
        image = image::imageops::thumbnail(&image, ICON, ICON);
    }
    Some(image)
}
