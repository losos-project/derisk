//! Painting the keyboard and following the finger on it.

use derisk::{
    animation::{ease, f},
    keyboard::Finger,
    motion,
    ui::to_rect,
};
use derisk_gpui::osk::OskView;
use mcsapi_compositor::{
    egui::{self, Color32, Id, LayerId, Order, Pos2, Rect, Sense, Stroke, UiBuilder, pos2, vec2},
    smithay_gpui::Button,
};

use crate::host::{
    Session,
    chrome_bar::input::{Placed, Pointer},
};

impl Session {
    /// Shows the keyboard while it is up. Called with the chrome, every
    /// frame.
    pub(in crate::host) fn osk_chrome(&mut self, ui: &egui::Ui) {
        let (up, palette) = (self.shell.keyboard_visible(), self.shell.palette_visible());
        let was = std::mem::replace(&mut self.osk.was, (up, palette));
        if was != (up, palette) {
            // It starts fresh for another field.
            self.osk.keyboard.reset();
            self.osk.opening += u64::from(up && !was.0);
        }
        let area = self.shell.keyboard_area();
        if let Some(area) = area {
            let ctx = ui.ctx();
            // It rises from the bottom edge as the film's does (24 frames,
            // expo-out); the windows above make room on the same curve.
            let risen = motion::appear(ctx, Id::new("derisk-osk-rise"), 0.0, f(24), ease::OUT);
            let whole = to_rect(area);
            let down = (whole.height() * (1.0 - risen)).round();
            let rect = whole.translate(vec2(0.0, down));
            self.osk_paint(ctx, rect);
            let pointer = ui.input(Pointer::of);
            let finger = Finger {
                at: pointer.at.map(|at| (at.x, at.y - down)),
                pressed: pointer.pressed.contains(&Button::Left),
                released: pointer.released.contains(&Button::Left),
            };
            let now = ui.input(|input| input.time);
            let osk = &mut self.osk;
            for typed in osk.touch.follow(&mut osk.keyboard, area, finger, now) {
                self.osk_type(typed);
            }
            if self.osk.touch.repeats() {
                ctx.request_repaint();
            }
        } else {
            self.osk.touch.lift();
        }
        let pace = self.pace();
        self.osk.draw(area, pace);
    }

    /// Paints the keyboard at `rect`.
    fn osk_paint(&mut self, ctx: &egui::Context, rect: Rect) {
        // A layer of its own in the tooltip order puts it above everything
        // else the chrome draws, the palette and dialogs included, for
        // drawing and for taps alike. A plain Ui rather than an Area: a new
        // Area spends its first frame measuring itself unseen, which would
        // let the first tap through.
        let id = Id::new("derisk-osk");
        let layer = LayerId::new(Order::Tooltip, id);
        let on = UiBuilder::new().layer_id(layer).max_rect(rect);
        let keys = egui::Ui::new(ctx.clone(), id, on);
        // Taps between keys stop here instead of reaching what is drawn
        // under the keyboard.
        keys.interact(rect, id.with("backdrop"), Sense::click());
        let painter = keys.painter();
        let theme = self.ui.theme;
        painter.rect_filled(rect, 0, theme.surface);
        let title = OskView::title(self.osk.opening);
        let picture = self.osk.link.picture();
        let Some(picture) = picture.filter(|p| p.title == title) else {
            let line = Stroke::new(1.0, theme.border);
            painter.hline(rect.x_range(), rect.top(), line);
            return;
        };
        let full = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
        painter.image(picture.texture, rect, full, Color32::WHITE);
        let placed = Placed {
            window: picture.window,
            rect,
            grab: false,
        };
        let scale = ctx.pixels_per_point();
        self.osk.link.point(scale, placed, &Pointer::default());
    }

    /// Whether `at` is on the keyboard, which is over everything else.
    pub(in crate::host) fn osk_has(&self, at: Pos2) -> bool {
        let area = self.shell.keyboard_area();
        area.is_some_and(|area| to_rect(area).contains(at))
    }
}
