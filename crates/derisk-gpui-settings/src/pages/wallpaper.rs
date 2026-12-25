//! The Wallpaper page: what the desktop and the lock screen show.

use derisk_settings_model::{Fit, WallpaperKind};
use gpui::{AnyElement, Context, Div, ParentElement, Styled, div, px};
use mcsapi_components_gpui::Input;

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
        let preview = self.preview(&w, (wide, wide * 0.625), cx);
        let kind = |s: &mut derisk_settings_model::Settings, kind| s.wallpaper.kind = kind;
        // Seven kinds are more than a row of segments holds.
        let background = Self::pick(cx, "kind", &kinds, w.kind, kind);
        let mut rows = vec![
            self.row("Preview", preview),
            self.row("Background", background),
        ];
        match w.kind {
            WallpaperKind::Default => {
                rows.push(self.note_row(cx, "derisk's gradient, tinted with the accent color."));
            }
            WallpaperKind::Color => rows.push(self.colour_row("Color", Field::Color, cx)),
            WallpaperKind::Gradient => {
                rows.push(self.colour_row("Top", Field::Color, cx));
                rows.push(self.colour_row("Bottom", Field::Color2, cx));
            }
            WallpaperKind::Image | WallpaperKind::Slideshow | WallpaperKind::Video => {
                rows.extend(self.file_rows(cx));
                let fits: Vec<(Fit, &str)> =
                    Fit::ALL.into_iter().map(|fit| (fit, fit.label())).collect();
                let fit = Self::pick(cx, "fit", &fits, w.fit, |s, fit| s.wallpaper.fit = fit);
                rows.push(self.row("Fit", fit));
                if w.fit == Fit::Fit {
                    rows.push(self.colour_row("Bars", Field::Color, cx));
                }
            }
            WallpaperKind::Web => rows.extend(self.web_rows(cx)),
        }
        rows.extend(self.timing_rows(cx));
        rows.extend(self.lock_rows(cx));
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
                .gap(px(8.0))
                .child(swatch)
                .child(Input::new(&input).width(140.0)),
        )
    }

    fn web_rows(&mut self, cx: &mut Context<Self>) -> Vec<Div> {
        let valid = self.typed_valid(Field::WebUrl, cx);
        vec![
            self.text_row(cx, "Address", Field::WebUrl),
            self.note_row(
                cx,
                if valid {
                    "Danube draws the page behind every window, without sound, keyboard or \
                     pointer, and with nothing of your browser's. If it fails to load, the \
                     default shows instead."
                } else {
                    "Type an address starting with https:// or http://, or a full path."
                },
            ),
        ]
    }
}
