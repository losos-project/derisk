//! The icon thread: each cached icon, decoded once.

use std::{collections::HashSet, io::Cursor, sync::Arc};

use crossbeam_channel::{Receiver, Sender};
use image::RgbaImage;

use super::{super::Event, Found};
use crate::{
    Themed,
    flatpak::{self, Flatpak, REMOTE},
};

/// The biggest icon edge the store draws, in pixels.
pub(super) const ICON: u32 = 128;

pub(super) fn icon_loop(
    flatpak: &dyn Flatpak,
    icons: &Receiver<(String, u32)>,
    events: &Sender<Event>,
    found: &Found,
    themed: Themed,
) {
    let themed = Arc::new(themed);
    if events.send(Event::Themed(themed.clone())).is_err() {
        return;
    }
    // Each file is decoded once; the app keeps the textures.
    let mut seen = HashSet::new();
    while let Ok((file, size)) = icons.recv() {
        if !seen.insert(file.clone()) {
            continue;
        }
        let image = if let Some(path) = themed.file(&file) {
            derisk_icons::load(path, ICON)
        } else {
            let installation = found.lock().ok().and_then(|f| f.clone());
            installation.and_then(|installation| {
                let path = flatpak::icon_path(&installation, REMOTE, &file, size);
                decode(&flatpak.read(&path).ok()?, ICON)
            })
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
    let mut image = reader
        .with_guessed_format()
        .ok()?
        .decode()
        .ok()?
        .into_rgba8();
    let longest = image.width().max(image.height());
    if longest > edge {
        // The other side shrinks as much, and never to nothing.
        let side = |side: u32| (side * edge / longest).max(1);
        let (width, height) = (side(image.width()), side(image.height()));
        image = image::imageops::thumbnail(&image, width, height);
    }
    Some(image)
}
