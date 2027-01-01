//! Painting the dialog on screen and giving it the pointer.

use std::time::Duration;

use derisk_gpui_shell::sheet::Style;
use derisk_motion::{ease, f};
use derisk_shell_ui::motion;
use mcsapi_compositor::canvas::{
    Canvas, Color32, Id, Order, Pos2, Rect, RectShape, Stroke, StrokeKind,
};

use super::Asker;
use crate::{
    Session,
    chrome_bar::input::{Placed, Pointer},
    overlay::pasted,
};

impl Session {
    /// Tells the app what to ask, paints its window over the dimmed desktop
    /// and gives it the pointer. Called with the chrome, every frame.
    pub(crate) fn sheet_chrome(&mut self, canvas: &Canvas) {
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
            canvas.request_repaint_after(Duration::from_millis(100));
        }
        let theme = self.ui.theme;
        let (dim, border, radius) = match shown.sheet.style {
            Style::Dialog => {
                let tokens = self.ui.tokens;
                let radius = f32::from(tokens.radius) + 2.0;
                (tokens.overlay.into(), tokens.border.into(), radius)
            }
            Style::Card => (Color32::from_black_alpha(140), theme.border, 12.0),
        };
        let screen = canvas.screen();
        let placed = self.sheet.ready().map(|picture| {
            let min = self.main_monitor().center() - picture.size / 2.0;
            let rect = Rect::from_min_size(Pos2::new(min.x.round(), min.y.round()), picture.size);
            (picture.texture, picture.window, rect)
        });
        // It takes the pointer from everything under it.
        let id = Id::new("derisk-sheet");
        let _ = canvas.sense(id, Order::Foreground, screen);
        let shown = motion::appear(canvas, id, 0.0, f(5), ease::OUT);
        let front = canvas.painter(Order::Foreground).faded(shown);
        front.rect_filled(screen, 0, dim);
        if let Some((texture, _, rect)) = placed {
            let picture = RectShape::filled(rect, radius, Color32::WHITE);
            front.rect(picture.with_texture(texture, Rect::WHOLE));
            let line = Stroke::new(1.0, border);
            front.rect_stroke(rect, radius, line, StrokeKind::Outside);
        }
        let Some((_, window, rect)) = placed else {
            return;
        };
        let mut pointer = if self.shell.synthetic_input() {
            Pointer::default()
        } else {
            Pointer::of(&canvas.frame())
        };
        // A tap on the on-screen keyboard is not one on what it covers.
        pointer.at = pointer.at.filter(|at| !self.osk_has(*at));
        let placed = Placed {
            window,
            rect,
            grab: false,
        };
        let scale = canvas.scale();
        self.sheet.link.point(scale, placed, &pointer);
        // What Ctrl+V fetched; an agent's never gets as far as fetching.
        if let Some(pasted) = pasted(canvas) {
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
