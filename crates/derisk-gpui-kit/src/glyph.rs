//! Symbolic icons: Papirus's files, tinted with the text colour, or a glyph
//! where no icon theme has one. And the theme's pictures, in their colours.

use std::{
    cell::{OnceCell, RefCell},
    collections::HashMap,
    path::PathBuf,
};

use derisk_icons::{FileKind, FileTypes};
use gpui::{
    AnyElement, App, Hsla, IntoElement, ParentElement, SharedString, Styled, StyledImage as _,
    Transformation, div, img, percentage, px, svg,
};
use mcsapi_components_gpui::Tokens;

/// The icon files found so far, until the icon theme changes.
#[derive(Default)]
pub struct Glyphs {
    generation: RefCell<u64>,
    files: RefCell<HashMap<String, Option<SharedString>>>,
    pictures: RefCell<HashMap<String, Option<PathBuf>>>,
    /// Read when the first file is drawn.
    types: OnceCell<FileTypes>,
}

impl Glyphs {
    /// The icon `name` of an entry in the navigation: the symbolic one in the
    /// colour of the text. Only a system's logo, which no theme has as one, is
    /// the theme's picture without its colours.
    pub fn entry(&self, name: &str, cx: &App) -> AnyElement {
        let size = 16.0;
        if name.starts_with("distributor-logo-")
            && self.symbol(name).is_none()
            && let Some(picture) = self.picture_file(name)
        {
            return img(picture)
                .grayscale(true)
                .flex_none()
                .size(px(size))
                .into_any_element();
        }
        self.show(name, size, Tokens::get(cx).foreground)
    }

    /// Symbolic icon `name`, `size` pixels square in `color`.
    pub fn show(&self, name: &str, size: f32, color: Hsla) -> AnyElement {
        match self.symbol(name) {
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

    /// An arrow to the right, turned clockwise by `turn` of a full circle.
    pub fn arrow(&self, turn: f32, size: f32, color: Hsla) -> AnyElement {
        match self.symbol("go-next") {
            Some(path) if path.ends_with(".svg") => svg()
                .external_path(path)
                .flex_none()
                .size(px(size))
                .text_color(color)
                .with_transformation(Transformation::rotate(percentage(turn)))
                .into_any_element(),
            // A picture or a letter does not turn.
            _ => self.show(
                if turn > 0.125 { "go-down" } else { "go-next" },
                size,
                color,
            ),
        }
    }

    /// The theme's picture for a file of `kind`, `size` pixels square, or a
    /// symbolic icon in `color` where it has none.
    pub fn file(&self, kind: FileKind<'_>, size: f32, color: Hsla) -> AnyElement {
        let types = self.types.get_or_init(FileTypes::installed);
        let mut icons = types.icons(kind).into_iter();
        icons
            .find_map(|icon| self.picture(&icon, size))
            .unwrap_or_else(|| self.show(kind.symbol(), size, color))
    }

    /// The theme's picture `name`, such as a system's logo, `size` pixels square and in its own colours.
    pub fn picture(&self, name: &str, size: f32) -> Option<AnyElement> {
        let picture = img(self.picture_file(name)?).flex_none().size(px(size));
        Some(picture.into_any_element())
    }

    fn picture_file(&self, name: &str) -> Option<PathBuf> {
        self.forget_old();
        let mut pictures = self.pictures.borrow_mut();
        // As large as a screen with twice the pixels shows it.
        let file = pictures
            .entry(name.to_owned())
            .or_insert_with(|| derisk_icons::find(name, 32));
        file.clone()
    }

    fn forget_old(&self) {
        let generation = derisk_icons::generation();
        if self.generation.replace(generation) != generation {
            self.files.borrow_mut().clear();
            self.pictures.borrow_mut().clear();
        }
    }

    fn symbol(&self, name: &str) -> Option<SharedString> {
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
