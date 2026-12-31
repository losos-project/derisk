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
    /// the apps in `chips`.
    pub fn draw(&mut self, ink: Color, chips: &[Chip]) {
        if self.ink != ink {
            self.ink = ink;
            self.old.extend(self.pictures.drain().map(|(_, old)| old));
        }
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
mod tests {
    use super::*;

    /// The colour the item's picture is drawn in, blue first.
    fn drawn(icons: &Icons) -> Vec<u8> {
        icons.get("chat").unwrap().as_bytes(0).unwrap().to_vec()
    }

    #[test]
    fn the_icons_follow_the_bars_colour() {
        let mut icons = Icons::default();
        let item = |id: &str, icon| TrayIcon {
            id: id.into(),
            icon,
            ..TrayIcon::default()
        };
        let red = Pixels::from_rgba(1, 1, vec![220, 30, 30, 255]).unwrap();
        let items = [item("chat", red), item("none", Pixels::default())];
        icons.replace(1, &items);
        icons.draw(Color::rgb(1, 2, 3), &[]);
        assert_eq!(drawn(&icons), [3, 2, 1, 255]);
        assert!(icons.get("none").is_none());
        icons.draw(Color::BLACK, &[]);
        assert_eq!(drawn(&icons), [0, 0, 0, 255]);
        assert_eq!(icons.old.len(), 1);
    }

    #[test]
    fn only_what_changed_is_drawn_again() {
        let item = |id: &str, red| TrayIcon {
            id: id.into(),
            icon: Pixels::from_rgba(1, 1, vec![red, 0, 0, 255]).unwrap(),
            ..TrayIcon::default()
        };
        let mut icons = Icons::default();
        icons.replace(1, &[item("chat", 1), item("sync", 1)]);
        icons.draw(Color::WHITE, &[]);
        let before = icons.get("chat").unwrap();
        icons.replace(2, &[item("chat", 1), item("sync", 2)]);
        assert!(Arc::ptr_eq(&before, &icons.get("chat").unwrap()));
        assert!(icons.get("sync").is_none());
        assert_eq!(icons.old.len(), 1);
    }
}
