//! Painting the cards over the desktop and giving them the pointer.

use derisk::{
    action::Action,
    tutorial,
    ui::{FOCUS_RING, to_rect},
};
use derisk_gpui::guide::{GuideView, HintView};
use mcsapi_compositor::{
    GpuiPicture,
    egui::{
        self, Align2, Color32, Id, Order, Pos2, Rect, Sense, Stroke, StrokeKind, epaint::RectShape,
        pos2, vec2,
    },
};

use super::{Layer, Open};
use crate::host::{
    Session,
    chrome_bar::input::{Placed, Pointer},
};

impl Layer {
    /// How round the cards are.
    const RADIUS: f32 = 12.0;
    /// Between a card and what it points at.
    const APART: f32 = 16.0;
}

impl Session {
    /// Whether the tour or the shortcuts have the pointer.
    pub(in crate::host) fn guide_up(&self) -> bool {
        self.guide.open.is_some()
    }

    /// Shows the tour or the shortcuts while they are open, and the keys
    /// that may follow. Called with the chrome, every frame.
    pub(in crate::host) fn guide_chrome(&mut self, ui: &egui::Ui) {
        self.guide_ask();
        self.hint_card(ui.ctx());
        let Some(open) = self.guide.open else {
            return;
        };
        let picture = self.guide.link.picture().cloned();
        // The step in the picture, which may be a frame behind.
        let drawn = picture
            .as_ref()
            .and_then(|picture| GuideView::drawn(&picture.title))
            .filter(|drawn| drawn.opening == self.guide.opening);
        let step = drawn.map_or(self.guide.step, |drawn| drawn.step);
        let target = match open {
            Open::Tour => self.guide_target(step),
            Open::Help => None,
        };
        if self.guide_dim(ui.ctx(), open, target) {
            let visible = Some(false);
            return self.dispatch(vec![Action::ShortcutHelp { visible }]);
        }
        let Some(picture) = picture.filter(|_| drawn.is_some()) else {
            return;
        };
        let rect = Self::guide_place(ui.ctx().content_rect(), target, picture.size);
        let over = self.guide_card(ui.ctx(), "derisk-guide", rect, &picture);
        let mut pointer = ui.input(Pointer::of);
        pointer.at = pointer.at.filter(|_| over);
        let placed = Placed {
            window: picture.window,
            rect,
            grab: false,
        };
        let scale = ui.ctx().pixels_per_point();
        self.guide.link.point(scale, placed, &pointer);
    }

    /// What the tour points at in `step`.
    fn guide_target(&self, step: usize) -> Option<Rect> {
        let target = self.ui.tour_target(tutorial::STEPS.get(step)?.target)?;
        Some(target.expand(4.0).intersect(to_rect(self.shell.output())))
    }

    /// Dims the screen around `target`, which gets a ring, and takes the
    /// pointer from all of it. Returns whether a click there closes the card.
    fn guide_dim(&self, ctx: &egui::Context, open: Open, target: Option<Rect>) -> bool {
        let screen = to_rect(self.shell.output());
        let alpha = match open {
            Open::Tour => 150,
            Open::Help => 120,
        };
        egui::Area::new(Id::new("derisk-guide-dim"))
            .order(Order::Foreground)
            .fixed_pos(screen.min)
            .fade_in(false)
            .show(ctx, |ui| {
                let (rect, response) = ui.allocate_exact_size(screen.size(), Sense::click());
                let painter = ui.painter();
                let shade = |r| painter.rect_filled(r, 0, Color32::from_black_alpha(alpha));
                let Some(t) = target else {
                    shade(rect);
                    return response.clicked() && open == Open::Help;
                };
                let across = rect.x_range();
                shade(Rect::from_x_y_ranges(across, rect.top()..=t.top()));
                shade(Rect::from_x_y_ranges(across, t.bottom()..=rect.bottom()));
                shade(Rect::from_x_y_ranges(rect.left()..=t.left(), t.y_range()));
                shade(Rect::from_x_y_ranges(t.right()..=rect.right(), t.y_range()));
                let ring = Stroke::new(FOCUS_RING, self.ui.theme.accent);
                painter.rect_stroke(t, 6, ring, StrokeKind::Outside);
                false
            })
            .inner
    }

    /// Where a card of `size` goes: below what it points at, above a target
    /// at the bottom edge, or in the middle when it points at nothing.
    fn guide_place(screen: Rect, target: Option<Rect>, size: egui::Vec2) -> Rect {
        let half = size.x / 2.0 + 1.0 + Layer::APART;
        let (align, at) = match target {
            Some(t) if t.center().y < screen.center().y => {
                let x = t.center().x;
                let x = x.max(screen.left() + half).min(screen.right() - half);
                (Align2::CENTER_TOP, pos2(x, t.bottom() + Layer::APART + 1.0))
            }
            Some(t) => {
                let y = t.top() - Layer::APART - 1.0;
                (Align2::CENTER_BOTTOM, pos2(screen.center().x, y))
            }
            None => (Align2::CENTER_CENTER, screen.center()),
        };
        let place = align.anchor_size(at, size);
        Rect::from_min_size(place.min.round(), size)
    }

    /// Paints what a window drew as a card at `rect`. Returns whether the
    /// pointer is the card's.
    fn guide_card(&self, ctx: &egui::Context, id: &str, rect: Rect, picture: &GpuiPicture) -> bool {
        egui::Area::new(Id::new(id))
            .order(Order::Tooltip)
            .fixed_pos(rect.min)
            .constrain(false)
            .show(ctx, |ui| {
                let (_, response) = ui.allocate_exact_size(rect.size(), Sense::click());
                let painter = ui.painter().with_clip_rect(ctx.content_rect());
                let full = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
                let card = RectShape::filled(rect, Layer::RADIUS, Color32::WHITE);
                painter.add(card.with_texture(picture.texture, full));
                let line = Stroke::new(1.0, self.ui.theme.border);
                painter.rect_stroke(rect, Layer::RADIUS, line, StrokeKind::Outside);
                response.contains_pointer() || response.is_pointer_button_down_on()
            })
            .inner
    }

    /// The keys that may follow, at the bottom of the screen.
    fn hint_card(&mut self, ctx: &egui::Context) {
        let Some(hint) = &self.guide.hint else {
            return;
        };
        let title = HintView::title(hint.id);
        let picture = self.guide.hints.picture();
        let Some(picture) = picture.filter(|p| p.title == title).cloned() else {
            return;
        };
        let screen = ctx.content_rect();
        let up = to_rect(self.shell.output()).height() * 0.08;
        let bottom = screen.bottom() - up - 1.0;
        let min = pos2(screen.center().x, bottom) - vec2(picture.size.x / 2.0, picture.size.y);
        let rect = Rect::from_min_size(min.round(), picture.size);
        self.guide_card(ctx, "derisk-key-hint", rect, &picture);
        let placed = Placed {
            window: picture.window,
            rect,
            grab: false,
        };
        let scale = ctx.pixels_per_point();
        self.guide.hints.point(scale, placed, &Pointer::default());
    }
}
