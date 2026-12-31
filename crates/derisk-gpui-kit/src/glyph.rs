//! Symbolic icons: Papirus's files, tinted with the text colour, or a glyph
//! where no icon theme has one. And the theme's pictures, in their colours.

use std::{cell::RefCell, collections::HashMap, path::PathBuf};

use gpui::{AnyElement, Hsla, IntoElement, ParentElement, SharedString, Styled, div, img, px, svg};

/// The icon files found so far, until the icon theme changes.
#[derive(Default)]
pub struct Glyphs {
    generation: RefCell<u64>,
    files: RefCell<HashMap<String, Option<SharedString>>>,
    pictures: RefCell<HashMap<String, Option<PathBuf>>>,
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
            Some(path) => img(PathBuf::from(path.as_ref()))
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

    /// The theme's picture `name`, such as a system's logo or the icon of a
    /// type of file, `size` pixels square and in its own colours.
    pub fn picture(&self, name: &str, size: f32) -> Option<AnyElement> {
        self.forget_old();
        let mut pictures = self.pictures.borrow_mut();
        // As large as a screen with twice the pixels shows it.
        let file = pictures
            .entry(name.to_owned())
            .or_insert_with(|| derisk_icons::find(name, 32));
        let picture = img(file.clone()?).flex_none().size(px(size));
        Some(picture.into_any_element())
    }

    fn forget_old(&self) {
        let generation = derisk_icons::generation();
        if self.generation.replace(generation) != generation {
            self.files.borrow_mut().clear();
            self.pictures.borrow_mut().clear();
        }
    }

    fn file(&self, name: &str) -> Option<SharedString> {
        self.forget_old();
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
