//! The Wallpaper page: what the desktop and the lock screen show.

use derisk_settings_model::{Fit, WallpaperKind};
use derisk_words::t;
use gpui::{AnyElement, Context, Div, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Input, Measure};

use super::preview::colour;
use crate::{SettingsWindow, field::Field};

impl SettingsWindow {
    pub(super) fn wallpaper(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let w = self.app.settings.wallpaper.clone();
        let kinds: Vec<(WallpaperKind, &str)> = WallpaperKind::ALL
            .into_iter()
            .map(|kind| (kind, kind.label()))
            .collect();
        let wide = self.room.fit(320.0);
        let preview = self.preview(&w.shown(), (wide, wide * 0.625), cx);
        let kind = |s: &mut derisk_settings_model::Settings, kind| s.wallpaper.kind = kind;
        // Seven kinds are more than a row of segments holds.
        let background = Self::pick(cx, "kind", &kinds, w.kind, kind);
        let mut rows = vec![
            self.row(t!("Preview"), preview),
            self.row(t!("Background"), background),
        ];
        match w.kind {
            WallpaperKind::Default => {}
            WallpaperKind::Color => rows.push(self.colour_row(t!("Color"), Field::Color, cx)),
            WallpaperKind::Gradient => {
                rows.push(self.colour_row(t!("Above"), Field::Color, cx));
                rows.push(self.colour_row(t!("Below"), Field::Color2, cx));
            }
            WallpaperKind::Image | WallpaperKind::Slideshow | WallpaperKind::Video => {
                rows.extend(self.file_rows(cx));
                let fits: Vec<(Fit, &str)> =
                    Fit::ALL.into_iter().map(|fit| (fit, fit.label())).collect();
                let fit = Self::pick(cx, "fit", &fits, w.fit, |s, fit| s.wallpaper.fit = fit);
                rows.push(self.row(t!("Fit"), fit));
                if w.fit == Fit::Fit {
                    rows.push(self.colour_row(t!("Bars"), Field::Color, cx));
                }
            }
            WallpaperKind::Web => rows.extend(self.web_rows(cx)),
        }
        rows.extend(self.timing_rows(cx));
        rows.extend(self.lock_rows(cx));
        // Last, as what it finds has no end.
        #[cfg(not(target_family = "wasm"))]
        if w.kind == WallpaperKind::Image {
            rows.extend(self.online_rows(&w, cx));
        }
        Self::rows(rows)
    }

    /// A colour typed as `#rrggbb`, beside a swatch of what it parses to.
    fn colour_row(&mut self, label: &'static str, which: Field, cx: &mut Context<Self>) -> Div {
        let input = self.field(which, cx);
        let typed = self.typed(which, cx);
        let shown = derisk_settings_model::Rgb::parse(typed.trim());
        let t = mcsapi_components_gpui::Tokens::get(cx);
        let swatch = div()
            .size(px(28.0))
            .flex_none()
            .rounded(px(6.0))
            .border_1()
            .border_color(t.border)
            .bg(shown.map_or(t.field, colour));
        self.row(
            label,
            div()
                .flex()
                .items_center()
                .gap(Measure::space(8.0))
                .child(swatch)
                .child(Input::new(&input).width(140.0)),
        )
    }

    fn web_rows(&mut self, cx: &mut Context<Self>) -> Vec<Div> {
        let mut rows = vec![self.text_row(cx, t!("Address"), Field::WebUrl)];
        if !self.typed_valid(Field::WebUrl, cx) {
            let line = t!("Type an address starting with https:// or http://, or a full path.");
            rows.push(self.note_row(cx, line));
        }
        rows
    }
}
