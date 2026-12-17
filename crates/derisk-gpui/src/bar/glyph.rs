//! The bar's symbolic icons: Papirus's files, tinted with the text colour,
//! as the egui bar drew them, or the same glyphs it fell back on.

use std::{cell::RefCell, collections::HashMap};

use gpui::{AnyElement, Hsla, IntoElement, ParentElement, SharedString, Styled, div, img, px, svg};

/// The icon files found so far, until the icon theme changes.
#[derive(Default)]
pub struct Glyphs {
    generation: RefCell<u64>,
    files: RefCell<HashMap<String, Option<SharedString>>>,
}

impl Glyphs {
    /// Symbolic icon `name`, `size` pixels square in `color`.
    pub fn show(&self, name: &str, size: f32, color: Hsla) -> AnyElement {
        match self.file(name) {
            Some(path) if path.ends_with(".svg") => svg()
                .external_path(path)
                .flex_none()
                .size(px(size))
                .text_color(color)
                .into_any_element(),
            Some(path) => img(std::path::PathBuf::from(path.as_ref()))
                .flex_none()
                .size(px(size))
                .into_any_element(),
            None => div()
                .flex_none()
                .size(px(size))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(size))
                .text_color(color)
                .child(derisk_icons::glyph(name))
                .into_any_element(),
        }
    }

    fn file(&self, name: &str) -> Option<SharedString> {
        let generation = derisk_icons::generation();
        if self.generation.replace(generation) != generation {
            self.files.borrow_mut().clear();
        }
        self.files
            .borrow_mut()
            .entry(name.to_owned())
            .or_insert_with(|| {
                derisk_icons::find_action(name)
                    .map(|path| SharedString::from(path.to_string_lossy().into_owned()))
            })
            .clone()
    }
}
