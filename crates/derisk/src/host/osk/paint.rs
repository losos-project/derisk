//! Painting the keyboard and following the finger on it.

use derisk::{
    animation::{ease, f},
    motion,
    ui::to_rect,
};
use derisk_gpui::osk::OskView;
use mcsapi_compositor::canvas::{Canvas, Color32, Id, Order, Pos2, Rect, Stroke, Vec2};

use crate::host::{
    Session,
    chrome_bar::input::{Placed, Pointer},
};

impl Session {
    /// Shows the keyboard while it is up. Called with the chrome, every
    /// frame.
    pub(in crate::host) fn osk_chrome(&mut self, canvas: &Canvas) {
        let (up, palette) = (self.shell.keyboard_visible(), self.shell.palette_visible());
        let was = std::mem::replace(&mut self.osk.was, (up, palette));
        if was != (up, palette) {
            // It starts fresh for another field.
            self.osk.keyboard.reset();
            self.osk.opening += u64::from(up && !was.0);
        }
        let area = self.shell.keyboard_area();
        if let Some(area) = area {
            // It rises from the bottom edge as the film's does (24 frames,
            // expo-out); the windows above make room on the same curve.
            let risen = motion::appear(canvas, Id::new("derisk-osk-rise"), 0.0, f(24), ease::OUT);
            let whole = to_rect(area);
            let down = (whole.height() * (1.0 - risen)).round();
            let rect = whole.translate(Vec2::new(0.0, down));
            self.osk_paint(canvas, rect);
            let finger = Pointer::of(&canvas.frame()).finger(down);
            let now = canvas.frame().input.time;
            let osk = &mut self.osk;
            for typed in osk.touch.follow(&mut osk.keyboard, area, finger, now) {
                self.osk_type(typed);
            }
            if self.osk.touch.repeats() {
                canvas.request_repaint();
            }
        } else {
            self.osk.touch.lift();
        }
        let pace = self.pace();
        self.osk.draw(area, pace);
    }

    /// Paints the keyboard at `rect`.
    fn osk_paint(&mut self, canvas: &Canvas, rect: Rect) {
        // The tooltip layer puts it above everything else the chrome draws,
        // the palette and dialogs included, for drawing and for taps alike.
        // Taps between keys stop here instead of reaching what is drawn
        // under the keyboard.
        canvas.sense(Id::new("derisk-osk"), Order::Tooltip, rect);
        let painter = canvas.painter(Order::Tooltip);
        let theme = self.ui.theme;
        painter.rect_filled(rect, 0, theme.surface);
        let title = OskView::title(self.osk.opening);
        let picture = self.osk.link.picture();
        let Some(picture) = picture.filter(|p| p.title == title) else {
            let line = Stroke::new(1.0, theme.border);
            // Through the middle of a row of pixels.
            let along = [rect.min, rect.right_top()].map(|at| at + Vec2::new(0.0, 0.5));
            painter.line(along.to_vec(), line);
            return;
        };
        painter.image(picture.texture, rect, Rect::WHOLE, Color32::WHITE);
        let placed = Placed {
            window: picture.window,
            rect,
            grab: false,
        };
        let scale = canvas.scale();
        self.osk.link.point(scale, placed, &Pointer::default());
    }

    /// Whether `at` is on the keyboard, which is over everything else.
    pub(in crate::host) fn osk_has(&self, at: Pos2) -> bool {
        let area = self.shell.keyboard_area();
        area.is_some_and(|area| to_rect(area).contains(at))
    }
}
