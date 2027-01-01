//! The Appearance page: the theme, its colours and the text size.

use derisk_settings_model::{Accent, ColorScheme, ThemeId};
use derisk_words::t;
use gpui::{
    AnyElement, Context, Div, Hsla, InteractiveElement as _, ParentElement, Rgba,
    StatefulInteractiveElement as _, Styled, div, prelude::FluentBuilder as _, px,
};
use mcsapi_components_gpui::{Measure, Tokens};

use crate::{SettingsWindow, dial::Dial};

impl SettingsWindow {
    pub(super) fn appearance(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let a = self.app.settings.appearance;
        // A named theme brings its own colors.
        let automatic = a.theme.is_automatic();
        let mut themes = vec![(ThemeId::AUTOMATIC, t!("Automatic").to_owned())];
        themes.extend(
            self.app
                .themes()
                .iter()
                .filter_map(|id| Some((ThemeId::parse(id)?, id.clone()))),
        );
        let mut rows = vec![
            self.row(
                t!("Theme"),
                Self::pick(cx, "theme", &themes, a.theme, |s, theme| {
                    s.appearance.theme = theme;
                }),
            ),
            self.row(
                t!("Style"),
                Self::choose(
                    cx,
                    "scheme",
                    &[
                        (ColorScheme::Dark, t!("Dark")),
                        (ColorScheme::Light, t!("Light")),
                    ],
                    a.scheme,
                    |s, scheme| s.appearance.scheme = scheme,
                )
                .enabled(automatic),
            ),
            self.row(t!("Accent"), Self::swatches(cx, a.accent, automatic)),
            self.row(
                t!("Text size"),
                self.dial(
                    cx,
                    Dial::new("text-size", a.text_scale, 0.75, 2.0).step(0.05),
                    |s, v| s.appearance.text_scale = v,
                ),
            ),
        ];
        rows.extend(self.motion_rows(cx));
        Self::rows(rows)
    }

    /// One circle per accent, the chosen one ringed.
    fn swatches(cx: &mut Context<Self>, current: Accent, enabled: bool) -> Div {
        let foreground = Tokens::get(cx).foreground;
        div()
            .flex()
            .gap(Measure::space(8.0))
            .when(!enabled, |row| row.opacity(0.5))
            .children(Accent::offered().map(|accent| {
                let [r, g, b, a] = accent.spec_color().to_f32();
                let colour: Hsla = Rgba { r, g, b, a }.into();
                let ring = if accent == current.chosen() {
                    foreground
                } else {
                    gpui::transparent_black()
                };
                div()
                    .id(accent.as_str())
                    .size(px(28.0))
                    .p(px(2.0))
                    .rounded_full()
                    .border_2()
                    .border_color(ring)
                    .when(enabled, |swatch| {
                        swatch
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.app.settings.appearance.accent = accent;
                                cx.notify();
                            }))
                    })
                    .child(div().size_full().rounded_full().bg(colour))
            }))
    }
}
