//! App icons: the thread decodes them, this turns them into pictures.

use std::{collections::HashMap, sync::Arc};

use derisk_store::{App, StoreModel};
use gpui::{
    AnyElement, ImageSource, IntoElement, ParentElement, RenderImage, Styled, div, img, px,
};
use image::{Frame, RgbaImage};
use mcsapi_components_gpui::Tokens;

use super::Store;

/// The pictures decoded so far, by icon file: `None` for one that could
/// not be.
#[derive(Default)]
pub(super) struct IconCache {
    pictures: HashMap<String, Option<Arc<RenderImage>>>,
}

impl IconCache {
    pub(super) fn insert(&mut self, file: String, image: Option<RgbaImage>) {
        let picture = image.map(Self::picture).map(Arc::new);
        self.pictures.insert(file, picture);
    }

    /// `image` as GPUI wants it: blue, green, red, alpha.
    fn picture(mut image: RgbaImage) -> RenderImage {
        for pixel in image.pixels_mut() {
            pixel.0.swap(0, 2);
        }
        RenderImage::new(vec![Frame::new(image)])
    }

    pub(super) fn get(&self, file: &str) -> Option<Arc<RenderImage>> {
        self.pictures.get(file)?.clone()
    }

    /// Whether the thread answered that there is no such picture.
    pub(super) fn failed(&self, file: &str) -> bool {
        self.pictures.get(file).is_some_and(Option::is_none)
    }

    /// Lets go of the screenshots, which take a megabyte or two each.
    pub(super) fn forget_screenshots(&mut self, cx: &mut gpui::App) {
        let old = self
            .pictures
            .extract_if(|file, _| StoreModel::is_screenshot(file));
        for (_, picture) in old {
            if let Some(picture) = picture {
                cx.drop_image(picture, None);
            }
        }
    }
}

impl Store {
    /// `app`'s icon at `size` pixels: its picture, or its initial on a tile
    /// while there is none. The first time, it asks the thread for it.
    pub(super) fn icon(&mut self, app: &App, size: f32, cx: &gpui::App) -> AnyElement {
        if let Some(file) = self.model.picture(app) {
            self.model.ask_icon(&file);
            if let Some(picture) = self.icons.get(&file) {
                return img(ImageSource::Render(picture))
                    .size(px(size))
                    .flex_none()
                    .into_any_element();
            }
        }
        Self::initial(&app.component.name, size, cx)
    }

    /// The first letter of `name` on a tile, in place of a picture.
    pub(super) fn initial(name: &str, size: f32, cx: &gpui::App) -> AnyElement {
        let t = Tokens::get(cx);
        let initial: String = name
            .chars()
            .next()
            .map_or_default(|c| c.to_uppercase().collect());
        div()
            .size(px(size))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(size / 5.0))
            .bg(t.field)
            .text_color(t.foreground)
            .text_size(px(size / 2.0))
            .child(initial)
            .into_any_element()
    }
}
