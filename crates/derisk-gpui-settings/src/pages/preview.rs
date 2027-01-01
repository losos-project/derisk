//! A miniature screen showing a wallpaper, and the pictures found to pick.

use derisk_settings_model::{Fit, Rgb, Wallpaper, WallpaperKind};
use derisk_words::t;
use gpui::{
    Context, Div, Hsla, InteractiveElement as _, IntoElement, ObjectFit, ParentElement, Rgba,
    SharedString, StatefulInteractiveElement as _, Styled, StyledImage as _, div, img,
    linear_color_stop, linear_gradient, prelude::FluentBuilder as _, px,
};
use mcsapi_components_gpui::{Measure, Tokens};

use crate::{SettingsWindow, thumbs::Thumb};

/// A colour of the settings as GPUI draws it.
pub(super) fn colour(rgb: Rgb) -> Hsla {
    Rgba {
        r: f32::from(rgb.0) / 255.0,
        g: f32::from(rgb.1) / 255.0,
        b: f32::from(rgb.2) / 255.0,
        a: 1.0,
    }
    .into()
}

impl SettingsWindow {
    /// A miniature screen of `size` showing `w`: pictures, videos and
    /// slideshows show their thumbnail as the session would fit it.
    pub(super) fn preview(
        &mut self,
        w: &Wallpaper,
        size: (f32, f32),
        cx: &mut Context<Self>,
    ) -> Div {
        let t = Tokens::get(cx);
        let gradient = |top: Rgb, bottom: Rgb| {
            div().size_full().bg(linear_gradient(
                180.0,
                linear_color_stop(colour(top), 0.0),
                linear_color_stop(colour(bottom), 1.0),
            ))
        };
        let default = || gradient(Rgb(17, 24, 39), Rgb(30, 27, 75));
        let mut note = None;
        let screen = match w.kind {
            WallpaperKind::Default => default(),
            WallpaperKind::Color => div().size_full().bg(colour(w.color)),
            WallpaperKind::Gradient => gradient(w.color, w.color2),
            WallpaperKind::Web => {
                note = Some(t!("Web page"));
                default()
            }
            WallpaperKind::Image | WallpaperKind::Slideshow | WallpaperKind::Video => {
                note = match w.kind {
                    WallpaperKind::Video => Some(t!("Video")),
                    WallpaperKind::Slideshow => Some(t!("Slideshow")),
                    _ => None,
                };
                match self.thumb(&w.path, cx) {
                    Thumb::Ready(picture) => div()
                        .size_full()
                        .bg(colour(w.color))
                        .child(img(picture).size_full().object_fit(Self::object_fit(w))),
                    other => {
                        let text = match other {
                            _ if w.path.as_os_str().is_empty() => t!("Choose a file"),
                            Thumb::Failed => t!("No preview"),
                            _ => t!("Loading…"),
                        };
                        default()
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(Measure::text(12.0))
                            .child(text)
                    }
                }
            }
        };
        div()
            .relative()
            .w(px(size.0))
            .h(px(size.1))
            .flex_none()
            .overflow_hidden()
            .rounded(px(6.0))
            .border_1()
            .border_color(t.border)
            .child(screen)
            .children(note.map(|text| {
                div()
                    .absolute()
                    .left(px(6.0))
                    .bottom(px(6.0))
                    .px(Measure::space(6.0))
                    .rounded(px(4.0))
                    .bg(gpui::black().opacity(0.63))
                    .text_size(Measure::text(11.0))
                    .text_color(gpui::white())
                    .child(SharedString::from(text))
            }))
    }

    /// How a picture sits on the screen. A video always fills, and Tile
    /// is drawn as Fill: the preview has no repeating.
    fn object_fit(w: &Wallpaper) -> ObjectFit {
        let fit = if w.kind == WallpaperKind::Video && w.fit != Fit::Fit {
            Fit::Fill
        } else {
            w.fit
        };
        match fit {
            Fit::Fill | Fit::Tile => ObjectFit::Cover,
            Fit::Fit => ObjectFit::Contain,
            Fit::Stretch => ObjectFit::Fill,
            Fit::Center => ObjectFit::None,
        }
    }

    /// A preview of the file at `path` as the background would show it,
    /// with its name under it, ringed while it is the one chosen.
    pub(super) fn tile(
        &mut self,
        w: &Wallpaper,
        path: &std::path::Path,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let t = Tokens::get(cx);
        let name = path.file_name().map_or_else(
            || path.display().to_string(),
            |n| n.to_string_lossy().into_owned(),
        );
        let shown = Wallpaper {
            path: path.to_owned(),
            fit: Fit::Fill,
            ..w.clone()
        };
        let chosen = w.path == path;
        let picked = path.to_owned();
        let preview = self.preview(&shown, (156.0, 98.0), cx);
        div()
            .id(SharedString::from(path.display().to_string()))
            .w(px(156.0))
            .flex()
            .flex_col()
            .gap(Measure::space(4.0))
            .cursor_pointer()
            .child(preview.when(chosen, |p| p.border_2().border_color(t.primary)))
            .child(
                div()
                    .text_size(Measure::text(11.0))
                    .overflow_hidden()
                    .child(name),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.app.settings.wallpaper.path.clone_from(&picked);
                this.type_into(
                    super::super::field::Field::Path,
                    picked.display().to_string(),
                    cx,
                );
            }))
            .into_any_element()
    }
}
