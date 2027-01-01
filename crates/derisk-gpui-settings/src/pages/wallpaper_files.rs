//! The Wallpaper page's pictures and videos, how long they stay, and the
//! lock screen.

use derisk_settings_model::{WallpaperKind, candidates, wallpaper_dirs};
use derisk_words::t;
use gpui::{Context, Div, ParentElement, Styled, div};
use mcsapi_components_gpui::{Button, ButtonVariant, Measure};

use crate::{SettingsWindow, dial::Dial, field::Field};
use derisk_gpui_kit::frame::Frame;

/// The longest a slideshow waits, in minutes.
const LONGEST: f32 = 1440.0;

impl SettingsWindow {
    pub(super) fn file_rows(&mut self, cx: &mut Context<Self>) -> Vec<Div> {
        let w = self.app.settings.wallpaper.clone();
        let label = if w.kind == WallpaperKind::Slideshow {
            t!("Folder")
        } else {
            t!("File")
        };
        let mut rows = vec![self.text_row(cx, label, Field::Path)];
        if !self.typed_valid(Field::Path, cx) {
            rows.push(self.note_row(cx, t!("Type a full path, starting with /.")));
        } else if !w.path.as_os_str().is_empty() && !derisk_sys::fs::exists(&w.path) {
            rows.push(self.note_row(cx, t!("Nothing is there yet; the default shows instead.")));
        }
        if self.found.as_ref().is_none_or(|(kind, _)| *kind != w.kind) {
            self.found = Some((w.kind, candidates(w.kind, &wallpaper_dirs())));
        }
        let found = self
            .found
            .as_ref()
            .map_or_default(|(_, found)| found.clone());
        if found.is_empty() {
            rows.push(self.note_row(cx, t!("Nothing found in Pictures, Videos or backgrounds.")));
        } else {
            let tiles = found.iter().map(|path| self.tile(&w, path, cx));
            let tiles = div()
                .flex()
                .flex_wrap()
                .gap(Measure::space(8.0))
                .children(tiles.collect::<Vec<_>>());
            rows.push(self.row(t!("Found"), tiles));
        }
        rows
    }

    pub(super) fn timing_rows(&mut self, cx: &mut Context<Self>) -> Vec<Div> {
        let w = self.app.settings.wallpaper.clone();
        let mut rows = Vec::new();
        if w.kind == WallpaperKind::Slideshow {
            // Minutes run from one to a day, so the slider moves on a log scale.
            let at = f32::from(w.interval_min).max(1.0).ln() / LONGEST.ln() * 100.0;
            let dial = Dial::new("interval", at, 0.0, 100.0)
                .shown(t!("%{interval_min} min", interval_min = w.interval_min));
            rows.push(self.row(
                t!("Change every"),
                self.dial(cx, dial, |s, at| {
                    let minutes = (at / 100.0 * LONGEST.ln()).exp().round();
                    s.wallpaper.interval_min = Dial::whole(minutes.clamp(1.0, LONGEST));
                }),
            ));
            rows.push(self.row(
                t!("Order"),
                Self::check(cx, "shuffle", t!("Shuffle"), w.shuffle, |s, on| {
                    s.wallpaper.shuffle = on;
                }),
            ));
        }
        if matches!(w.kind, WallpaperKind::Video | WallpaperKind::Web) {
            let pauses = div()
                .w_full()
                .flex()
                .flex_col()
                .gap(Measure::space(8.0))
                .child(Self::line(Self::check(
                    cx,
                    "covered",
                    t!("When a window covers it"),
                    w.pause_when_covered,
                    |s, on| s.wallpaper.pause_when_covered = on,
                )))
                .child(Self::line(Self::check(
                    cx,
                    "low-power",
                    t!("While saving energy"),
                    w.pause_in_low_power,
                    |s, on| s.wallpaper.pause_in_low_power = on,
                )));
            rows.push(self.row(t!("Pause"), pauses));
        }
        rows
    }

    /// The lock screen's picture: a path, or empty for derisk's gradient.
    pub(super) fn lock_rows(&mut self, cx: &mut Context<Self>) -> Vec<Div> {
        let w = self.app.settings.wallpaper.clone();
        let mut instead = Vec::new();
        let desktop = w.kind == WallpaperKind::Image && !w.path.as_os_str().is_empty();
        if desktop && w.lock_screen != w.path {
            instead.push(
                Button::new(t!("The same"))
                    .variant(ButtonVariant::Outline)
                    .on_click(cx.listener(|this, _, _, cx| {
                        let path = this.app.settings.wallpaper.path.clone();
                        this.app.settings.wallpaper.lock_screen.clone_from(&path);
                        this.type_into(Field::LockPath, path.display().to_string(), cx);
                    })),
            );
        }
        if !w.lock_screen.as_os_str().is_empty() {
            instead.push(
                Button::new(t!("Gradient"))
                    .variant(ButtonVariant::Outline)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.app.settings.wallpaper.lock_screen = std::path::PathBuf::new();
                        this.type_into(Field::LockPath, String::new(), cx);
                    })),
            );
        }
        let wrong = if !self.typed_valid(Field::LockPath, cx) {
            Some(t!("Type a full path, starting with /."))
        } else if !w.lock_screen.as_os_str().is_empty() && !derisk_sys::fs::exists(&w.lock_screen) {
            Some(t!("Nothing is there yet; the gradient shows instead."))
        } else {
            None
        };
        let mut rows = vec![self.text_row(cx, t!("Lock screen"), Field::LockPath)];
        if !instead.is_empty() {
            let instead = Frame::actions("lock-instead", t!("Show another"), instead);
            rows.push(self.row("", instead));
        }
        rows.extend(wrong.map(|line| self.note_row(cx, line)));
        rows
    }
}
