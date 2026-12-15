//! App icons: the thread decodes them, this turns them into pictures.

use std::{collections::HashMap, sync::Arc};

use derisk_store::App;
use gpui::{
    AnyElement, ImageSource, IntoElement, ParentElement, RenderImage, Styled, div, img, px,
};
use image::{Frame, RgbaImage};
use mcsapi_components_gpui::Tokens;
use mcsapi_ui::egui::ColorImage;

use super::Store;

/// The pictures decoded so far, by icon file: `None` for one that could
/// not be.
#[derive(Default)]
pub(super) struct IconCache {
    pictures: HashMap<String, Option<Arc<RenderImage>>>,
}

impl IconCache {
    pub(super) fn insert(&mut self, file: String, image: Option<&ColorImage>) {
        let picture = image.and_then(Self::picture).map(Arc::new);
        self.pictures.insert(file, picture);
    }

    /// `image` as GPUI wants it: blue, green, red, alpha.
    fn picture(image: &ColorImage) -> Option<RenderImage> {
        let [width, height] = image.size;
        let mut bytes = Vec::with_capacity(width * height * 4);
        for pixel in &image.pixels {
            let [r, g, b, a] = pixel.to_array();
            bytes.extend([b, g, r, a]);
        }
        let buffer = RgbaImage::from_raw(
            u32::try_from(width).ok()?,
            u32::try_from(height).ok()?,
            bytes,
        )?;
        Some(RenderImage::new(vec![Frame::new(buffer)]))
    }

    fn get(&self, file: &str) -> Option<Arc<RenderImage>> {
        self.pictures.get(file)?.clone()
    }
}

impl Store {
    /// `app`'s icon at `size` pixels: its picture, or its initial on a tile
    /// while there is none. The first time, it asks the thread for it.
    pub(super) fn icon(&mut self, app: &App, size: f32, cx: &gpui::App) -> AnyElement {
        if let Some((file, wanted)) = &app.component.icon {
            self.model.ask_icon(file, *wanted);
            if let Some(picture) = self.icons.get(file) {
                return img(ImageSource::Render(picture))
                    .size(px(size))
                    .flex_none()
                    .into_any_element();
            }
        }
        let t = Tokens::get(cx);
        let initial: String = app
            .component
            .name
            .chars()
            .next()
            .map(|c| c.to_uppercase().collect())
            .unwrap_or_default();
        div()
            .size(px(size))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(size / 5.0))
            .bg(t.field)
            .text_color(t.muted_foreground)
            .text_size(px(size / 2.0))
            .child(initial)
            .into_any_element()
    }
}
