//! Tray icons as pictures GPUI can draw, all in one colour.

use std::{collections::HashMap, path::Path, sync::Arc};

use derisk_bar::{Chip, Pixels, TrayIcon};
use gpui::{App, RenderImage, Window};
use image::{Frame, RgbaImage};
use mcsapi_theme::Color;

/// The tray's icons, kept until the tray or their colour changes.
#[derive(Default)]
pub struct Icons {
    generation: Option<u64>,
    items: Vec<TrayIcon>,
    /// What the pictures are drawn in.
    ink: Color,
    pictures: HashMap<String, Arc<RenderImage>>,
    /// Pictures no longer shown, which GPUI keeps until it is told.
    old: Vec<Arc<RenderImage>>,
    /// The shapes of apps' icon files, by path.
    files: HashMap<String, Pixels>,
    /// The drawings of indicators that have a picture.
    drawings: Vec<String>,
}

impl Icons {
    /// How large an app's icon file is drawn: sharp on a scaled screen too.
    const SIDE: u32 = 48;

    /// The tray generation these icons are of, for asking only what changed.
    #[must_use]
    pub fn generation(&self) -> Option<u64> {
        self.generation
    }

    /// Replaces the icons with `items`, the tray at `generation`.
    pub fn replace(&mut self, generation: u64, items: &[TrayIcon]) {
        self.generation = Some(generation);
        let before = std::mem::replace(&mut self.items, items.to_vec());
        for gone in before.iter().filter(|item| !items.contains(item)) {
            self.old.extend(self.pictures.remove(&gone.id));
        }
    }

    /// Draws what is not drawn yet in `ink`: the tray's icons, and those of
    /// the apps and indicators in `chips`.
    pub fn draw(&mut self, ink: Color, chips: &[Chip]) {
        if self.ink != ink {
            self.ink = ink;
            self.old.extend(self.pictures.drain().map(|(_, old)| old));
        }
        self.indicators(chips);
        for chip in chips {
            if let Chip::Attention {
                icon: Some(path), ..
            } = chip
                && !self.pictures.contains_key(path)
            {
                let shape = self.files.entry(path.clone());
                let shape = shape.or_insert_with(|| Self::shape(path));
                let picture = Self::picture(shape, ink);
                self.pictures
                    .extend(picture.map(|picture| (path.clone(), picture)));
            }
        }
        for item in &self.items {
            if !self.pictures.contains_key(&item.id) {
                let picture = Self::picture(&item.icon, ink);
                self.pictures
                    .extend(picture.map(|picture| (item.id.clone(), picture)));
            }
        }
    }

    /// Draws the indicators in `chips`, and lets go of what they no longer
    /// are: one that counts up has a drawing for every percent.
    fn indicators(&mut self, chips: &[Chip]) {
        let now = chips.iter().filter_map(|chip| match chip {
            Chip::Indicator(told) => Some(told.drawing()),
            _ => None,
        });
        let before = std::mem::replace(&mut self.drawings, now.collect());
        for gone in before.iter().filter(|svg| !self.drawings.contains(svg)) {
            self.old.extend(self.pictures.remove(gone));
        }
        for svg in &self.drawings {
            if !self.pictures.contains_key(svg) {
                let shape = derisk_icons::decode(svg.as_bytes(), true, Self::SIDE);
                let shape = shape.and_then(|drawn| {
                    let (width, height) = drawn.dimensions();
                    Pixels::from_rgba(width, height, drawn.into_raw())
                });
                let picture = shape.and_then(|shape| Self::picture(&shape, self.ink));
                self.pictures
                    .extend(picture.map(|picture| (svg.clone(), picture)));
            }
        }
    }

    /// Has GPUI let go of the pictures no longer shown. Some apps draw a new
    /// one every second.
    pub fn forget(&mut self, window: &mut Window, cx: &mut App) {
        for old in self.old.drain(..) {
            cx.drop_image(old, Some(window));
        }
    }

    /// The tray's items, in order.
    #[must_use]
    pub fn items(&self) -> &[TrayIcon] {
        &self.items
    }

    /// The picture for the item, or the icon file, `id`.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<Arc<RenderImage>> {
        self.pictures.get(id).cloned()
    }

    /// The shape of the icon in the file at `path`, or an empty one.
    fn shape(path: &str) -> Pixels {
        let icon = derisk_icons::load(Path::new(path), Self::SIDE);
        let icon = icon.and_then(|icon| {
            let (width, height) = icon.dimensions();
            Pixels::from_rgba(width, height, icon.into_raw())
        });
        icon.unwrap_or_default().shape()
    }

    /// `shape` in `ink`, or `None` for an empty one.
    fn picture(shape: &Pixels, ink: Color) -> Option<Arc<RenderImage>> {
        if shape.rgba.is_empty() {
            return None;
        }
        let alpha = shape.rgba.as_chunks::<4>().0.iter().map(|pixel| pixel[3]);
        // GPUI has blue first.
        let inked = alpha.flat_map(|a| [ink.b, ink.g, ink.r, a]).collect();
        let picture = RgbaImage::from_raw(shape.width, shape.height, inked)?;
        Some(Arc::new(RenderImage::new([Frame::new(picture)])))
    }
}

#[cfg(test)]
mod tests;
