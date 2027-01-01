//! Painting the cards over the desktop and giving them the pointer.

use derisk_actions::action::Action;
use derisk_gpui_shell::guide::{GuideView, HintView};
use derisk_motion::{ease, f};
use derisk_shell_ui::{
    motion, tutorial,
    ui::{FOCUS_RING, around, to_rect},
};
use mcsapi_compositor::{
    GpuiPicture,
    canvas::{Align2, Canvas, Color32, Id, Order, Pos2, Rect, RectShape, Stroke, StrokeKind, Vec2},
};

use super::{Layer, Open};
use crate::{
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
    pub(crate) fn guide_up(&self) -> bool {
        self.guide.open.is_some()
    }

    /// Shows the tour or the shortcuts while they are open, and the keys
    /// that may follow. Called with the chrome, every frame.
    pub(crate) fn guide_chrome(&mut self, canvas: &Canvas) {
        self.guide_ask();
        self.hint_card(canvas);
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
        if self.guide_dim(canvas, open, target) {
            let visible = Some(false);
            return self.dispatch(vec![Action::ShortcutHelp { visible }]);
        }
        let Some(picture) = picture.filter(|_| drawn.is_some()) else {
            return;
        };
        let rect = Self::guide_place(self.main_monitor(), target, picture.size);
        let over = self.guide_card(canvas, "derisk-guide", rect, &picture);
        let mut pointer = Pointer::of(&canvas.frame());
        pointer.at = pointer.at.filter(|_| over);
        let placed = Placed {
            window: picture.window,
            rect,
            grab: false,
        };
        let scale = canvas.scale();
        self.guide.link.point(scale, placed, &pointer);
    }

    /// What the tour points at in `step`.
    fn guide_target(&self, step: usize) -> Option<Rect> {
        let step = self.guide_step(*tutorial::STEPS.get(step)?);
        let target = self.ui.tour_target(step.target)?;
        Some(target.expand(4.0).intersect(to_rect(self.shell.output())))
    }

    /// Dims the screen around `target`, which gets a ring, and takes the
    /// pointer from all of it. Returns whether a click there closes the card.
    fn guide_dim(&self, canvas: &Canvas, open: Open, target: Option<Rect>) -> bool {
        let screen = canvas.screen();
        let alpha = match open {
            Open::Tour => 150,
            Open::Help => 120,
        };
        let id = Id::new("derisk-guide-dim");
        let touch = canvas.sense(id, Order::Foreground, screen);
        let painter = canvas.painter(Order::Foreground);
        let shade = Color32::from_black_alpha(alpha);
        let Some(target) = target else {
            painter.rect_filled(screen, 0, shade);
            return touch.clicked && open == Open::Help;
        };
        for side in around(screen, target) {
            painter.rect_filled(side, 0, shade);
        }
        let ring = Stroke::new(FOCUS_RING, self.ui.theme.accent);
        painter.rect_stroke(target, 6, ring, StrokeKind::Outside);
        false
    }

    /// Where a card of `size` goes: below what it points at, above a target
    /// at the bottom edge, or in the middle when it points at nothing.
    fn guide_place(screen: Rect, target: Option<Rect>, size: Vec2) -> Rect {
        let half = size.x / 2.0 + 1.0 + Layer::APART;
        let (align, at) = match target {
            Some(t) if t.center().y < screen.center().y => {
                let x = t.center().x;
                let x = x.max(screen.left() + half).min(screen.right() - half);
                (
                    Align2::CENTER_TOP,
                    Pos2::new(x, t.bottom() + Layer::APART + 1.0),
                )
            }
            Some(t) => {
                let y = t.top() - Layer::APART - 1.0;
                (Align2::CENTER_BOTTOM, Pos2::new(screen.center().x, y))
            }
            None => (Align2::CENTER_CENTER, screen.center()),
        };
        let place = align.anchor_size(at, size);
        Rect::from_min_size(place.min.round(), size)
    }

    /// Paints what a window drew as a card at `rect`. Returns whether the
    /// pointer is the card's.
    fn guide_card(&self, canvas: &Canvas, id: &str, rect: Rect, picture: &GpuiPicture) -> bool {
        let id = Id::new(id);
        let shown = motion::appear(canvas, id, 0.0, f(5), ease::OUT);
        let painter = canvas.painter(Order::Tooltip).faded(shown);
        let card = RectShape::filled(rect, Layer::RADIUS, Color32::WHITE);
        painter.rect(card.with_texture(picture.texture, Rect::WHOLE));
        let line = Stroke::new(1.0, self.ui.theme.border);
        painter.rect_stroke(rect, Layer::RADIUS, line, StrokeKind::Outside);
        canvas.sense(id, Order::Tooltip, rect).owns()
    }

    /// The keys that may follow, at the bottom of the screen.
    fn hint_card(&mut self, canvas: &Canvas) {
        let Some(hint) = &self.guide.hint else {
            return;
        };
        let title = HintView::title(hint.id);
        let picture = self.guide.hints.picture();
        let Some(picture) = picture.filter(|p| p.title == title).cloned() else {
            return;
        };
        let screen = self.main_monitor();
        let up = screen.height() * 0.08;
        let bottom = screen.bottom() - up - 1.0;
        let min =
            Pos2::new(screen.center().x, bottom) - Vec2::new(picture.size.x / 2.0, picture.size.y);
        let rect = Rect::from_min_size(min.round(), picture.size);
        self.guide_card(canvas, "derisk-key-hint", rect, &picture);
        let placed = Placed {
            window: picture.window,
            rect,
            grab: false,
        };
        let scale = canvas.scale();
        self.guide.hints.point(scale, placed, &Pointer::default());
    }
}
