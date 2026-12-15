//! Tray icons as pictures GPUI can draw.

use std::{collections::HashMap, sync::Arc};

use derisk_bar::{Pixels, TrayIcon};
use gpui::{Image, ImageFormat};
use image::{ExtendedColorType, ImageEncoder, codecs::png::PngEncoder};

/// The tray's icons, kept until the tray changes.
#[derive(Default)]
pub struct Icons {
    generation: Option<u64>,
    items: Vec<TrayIcon>,
    pictures: HashMap<String, Arc<Image>>,
}

impl Icons {
    /// The tray generation these icons are of, for asking only what changed.
    #[must_use]
    pub fn generation(&self) -> Option<u64> {
        self.generation
    }

    /// Replaces the icons with `items`, the tray at `generation`.
    pub fn replace(&mut self, generation: u64, items: &[TrayIcon]) {
        self.generation = Some(generation);
        self.items = items.to_vec();
        self.pictures = items
            .iter()
            .filter_map(|item| Some((item.id.clone(), Self::picture(&item.icon)?)))
            .collect();
    }

    /// The tray's items, in order.
    #[must_use]
    pub fn items(&self) -> &[TrayIcon] {
        &self.items
    }

    /// The picture for item `id`.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<Arc<Image>> {
        self.pictures.get(id).cloned()
    }

    fn picture(pixels: &Pixels) -> Option<Arc<Image>> {
        let mut png = Vec::new();
        PngEncoder::new(&mut png)
            .write_image(
                &pixels.rgba,
                pixels.width,
                pixels.height,
                ExtendedColorType::Rgba8,
            )
            .ok()?;
        Some(Arc::new(Image::from_bytes(ImageFormat::Png, png)))
    }
}
