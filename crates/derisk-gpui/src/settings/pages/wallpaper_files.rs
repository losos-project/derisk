//! The Wallpaper page's pictures and videos, how long they stay, and the
//! lock screen.

use derisk_settings::{WallpaperKind, candidates, wallpaper_dirs};
use gpui::{Context, Div, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonVariant};

use crate::settings::{SettingsWindow, dial::Dial, fields::Field};

/// The longest a slideshow waits, in minutes.
const LONGEST: f32 = 1440.0;

impl SettingsWindow {
    pub(super) fn file_rows(&mut self, cx: &mut Context<Self>) -> Vec<Div> {
        let w = self.app.settings.wallpaper.clone();
        let label = if w.kind == WallpaperKind::Slideshow {
            "Folder"
        } else {
            "File"
        };
        let mut rows = vec![self.text_row(cx, label, Field::Path)];
        if !self.typed_valid(Field::Path, cx) {
            rows.push(self.note_row(cx, "Type a full path, starting with /."));
        } else if !w.path.as_os_str().is_empty() && !derisk_sys::fs::exists(&w.path) {
            rows.push(self.note_row(cx, "Nothing is there yet; the default shows instead."));
        }
        if self.found.as_ref().is_none_or(|(kind, _)| *kind != w.kind) {
            self.found = Some((w.kind, candidates(w.kind, &wallpaper_dirs())));
        }
        let found = self
            .found
            .as_ref()
            .map(|(_, found)| found.clone())
            .unwrap_or_default();
        if found.is_empty() {
            rows.push(self.note_row(cx, "Nothing found in Pictures, Videos or backgrounds."));
        } else {
            let tiles = found.iter().map(|path| self.tile(&w, path, cx));
            let tiles = div()
                .flex()
                .flex_wrap()
                .gap(px(8.0))
                .children(tiles.collect::<Vec<_>>());
            rows.push(self.row("Found", tiles));
        }
        rows
    }

    pub(super) fn timing_rows(&mut self, cx: &mut Context<Self>) -> Vec<Div> {
        let w = self.app.settings.wallpaper.clone();
        let mut rows = Vec::new();
        if w.kind == WallpaperKind::Slideshow {
            // Minutes run from one to a day, so the slider moves on a log scale.
            let at = f32::from(w.interval_min).max(1.0).ln() / LONGEST.ln() * 100.0;
            let dial =
                Dial::new("interval", at, 0.0, 100.0).shown(format!("{} min", w.interval_min));
            rows.push(self.row(
                "Change every",
                self.dial(cx, dial, |s, at| {
                    let minutes = (at / 100.0 * LONGEST.ln()).exp().round();
                    s.wallpaper.interval_min = Dial::whole(minutes.clamp(1.0, LONGEST));
                }),
            ));
            rows.push(self.row(
                "Order",
                Self::check(cx, "shuffle", "Shuffle", w.shuffle, |s, on| {
                    s.wallpaper.shuffle = on;
                }),
            ));
        }
        if matches!(w.kind, WallpaperKind::Video | WallpaperKind::Web) {
            let pauses = div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(Self::check(
                    cx,
                    "covered",
                    "While a window fills the screen",
                    w.pause_when_covered,
                    |s, on| s.wallpaper.pause_when_covered = on,
                ))
                .child(Self::check(
                    cx,
                    "low-power",
                    "In low power mode",
                    w.pause_in_low_power,
                    |s, on| s.wallpaper.pause_in_low_power = on,
                ));
            rows.push(self.row("Pause", pauses));
        }
        if w.kind == WallpaperKind::Video {
            rows.push(self.note_row(
                cx,
                "Videos loop without sound. They are decoded by ffmpeg at up to 30 fps.",
            ));
        }
        rows
    }

    /// The lock screen's picture: a path, or empty for derisk's gradient.
    pub(super) fn lock_rows(&mut self, cx: &mut Context<Self>) -> Vec<Div> {
        let w = self.app.settings.wallpaper.clone();
        let mut buttons = div().flex().flex_wrap().gap(px(8.0));
        let mut any = false;
        let desktop = w.kind == WallpaperKind::Image && !w.path.as_os_str().is_empty();
        if desktop && w.lock_screen != w.path {
            any = true;
            buttons = buttons.child(
                Button::new("Use the background")
                    .variant(ButtonVariant::Outline)
                    .on_click(cx.listener(|this, _, _, cx| {
                        let path = this.app.settings.wallpaper.path.clone();
                        this.app.settings.wallpaper.lock_screen.clone_from(&path);
                        this.type_into(Field::LockPath, path.display().to_string(), cx);
                    })),
            );
        }
        if !w.lock_screen.as_os_str().is_empty() {
            any = true;
            buttons = buttons.child(
                Button::new("Gradient")
                    .variant(ButtonVariant::Outline)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.app.settings.wallpaper.lock_screen = std::path::PathBuf::new();
                        this.type_into(Field::LockPath, String::new(), cx);
                    })),
            );
        }
        let note = if !self.typed_valid(Field::LockPath, cx) {
            "Type a full path, starting with /."
        } else if !w.lock_screen.as_os_str().is_empty() && !derisk_sys::fs::exists(&w.lock_screen) {
            "Nothing is there yet; the gradient shows instead."
        } else {
            "A picture fills the screen, darkened so the clock stays readable."
        };
        let mut rows = vec![self.text_row(cx, "Lock screen", Field::LockPath)];
        if any {
            rows.push(self.row("", buttons));
        }
        rows.push(self.note_row(cx, note));
        rows
    }
}
