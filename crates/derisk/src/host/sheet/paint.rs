//! Painting the dialog on screen and giving it the pointer.

use std::time::Duration;

use derisk_gpui::sheet::Style;
use mcsapi_compositor::egui::{self, Color32, Rect, Stroke, StrokeKind, epaint::RectShape, pos2};

use super::Asker;
use crate::host::{
    Session,
    chrome_bar::input::{Placed, Pointer},
    overlay::pasted,
};

impl Session {
    /// Tells the app what to ask, paints its window over the dimmed desktop
    /// and gives it the pointer. Called with the chrome, every frame.
    pub(in crate::host) fn sheet_chrome(&mut self, ui: &egui::Ui) {
        if let Some(report) = &mut self.report {
            report.reporter.poll();
        }
        self.sheet_ask();
        let Some(shown) = &self.sheet.shown else {
            return;
        };
        let waits = match shown.asker {
            Asker::Polkit(_) => true,
            Asker::Report => self.report.as_ref().is_some_and(|r| r.reporter.busy()),
            _ => false,
        };
        if waits {
            // Their programs answer between frames, the reader's prompt too.
            ui.ctx().request_repaint_after(Duration::from_millis(100));
        }
        let theme = self.ui.theme;
        let (dim, border, radius) = match shown.sheet.style {
            Style::Dialog => {
                let tokens = mcsapi_components::Tokens::current(ui.ctx());
                (tokens.overlay, tokens.border, tokens.card_radius())
            }
            Style::Card => (Color32::from_black_alpha(140), theme.border, 12.into()),
        };
        let screen = ui.ctx().content_rect();
        let placed = self.sheet.ready().map(|picture| {
            let min = screen.center() - picture.size / 2.0;
            let rect = Rect::from_min_size(pos2(min.x.round(), min.y.round()), picture.size);
            (picture.texture, picture.window, rect)
        });
        // A modal takes the pointer from everything under it.
        egui::Modal::new(egui::Id::new("derisk-sheet"))
            .backdrop_color(dim)
            .frame(egui::Frame::NONE)
            .show(ui.ctx(), |ui| {
                ui.allocate_exact_size(egui::Vec2::splat(1.0), egui::Sense::click());
                let Some((texture, _, rect)) = placed else {
                    return;
                };
                let painter = ui.painter().with_clip_rect(screen);
                let full = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
                let picture = RectShape::filled(rect, radius, Color32::WHITE);
                painter.add(picture.with_texture(texture, full));
                let line = Stroke::new(1.0, border);
                painter.rect_stroke(rect, radius, line, StrokeKind::Outside);
            });
        let Some((_, window, rect)) = placed else {
            return;
        };
        let mut pointer = if self.shell.synthetic_input() {
            Pointer::default()
        } else {
            ui.input(Pointer::of)
        };
        // A tap on the on-screen keyboard is not one on what it covers.
        pointer.at = pointer.at.filter(|at| !self.osk_has(*at));
        let placed = Placed {
            window,
            rect,
            grab: false,
        };
        let scale = ui.ctx().pixels_per_point();
        self.sheet.link.point(scale, placed, &pointer);
        // What Ctrl+V fetched; an agent's never gets as far as fetching.
        if let Some(pasted) = pasted(ui) {
            self.sheet_input(pasted);
        }
    }

    /// Says what to ask when that changed.
    fn sheet_ask(&mut self) {
        let mut question = self.question();
        let shown = self.sheet.shown.as_ref();
        if let Some(question) = &mut question {
            question.sheet.id = match shown.filter(|shown| shown.asker == question.asker) {
                Some(shown) => shown.sheet.id,
                None => self.sheet.last + 1,
            };
            self.sheet.last = question.sheet.id;
        } else {
            self.sheet.typing = false;
        }
        let sheet = |question: Option<&super::Question>| question.map(|q| q.sheet.clone());
        if sheet(shown) != sheet(question.as_ref()) {
            self.sheet.link.show(sheet(question.as_ref()));
        }
        self.sheet.shown = question;
    }
}
