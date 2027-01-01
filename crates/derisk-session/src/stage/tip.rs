//! What the slot for a new workspace says under a pointer that rests on it.

use derisk_words::t;
use std::time::Duration;

use derisk_gpui_shell::sketch::{Ground, Ink, Mark, Part};
use derisk_shell::overview::{Target, Tile};
use derisk_shell_ui::ui::to_rect;
use mcsapi_compositor::canvas::{Canvas, Color32, Order, Rect, Stroke, StrokeKind, Vec2};

use super::{Layer, atlas::Atlas, part::Name};
use crate::Session;

impl Layer {
    /// How long the pointer rests before it is told.
    const REST: Duration = Duration::from_millis(500);
    const TIP: (f32, f32) = (113.0, 30.0);

    /// The picture of it.
    pub(super) fn tip() -> Part {
        let words = Mark::Words {
            at: (Self::TIP.0 / 2.0, Self::TIP.1 / 2.0),
            width: Self::TIP.0 - 8.0,
            size: 13.0,
            icon: None,
            text: t!("New workspace").to_owned(),
            ink: Ink::Normal,
        };
        Part {
            id: Name::Tip.id(),
            size: Self::TIP,
            ground: Ground::Background,
            marks: vec![words],
        }
    }
}

impl Session {
    /// Whether `n` is the slot for a new workspace, which is about to be
    /// picked.
    pub(super) fn stage_new(&self, n: u64) -> bool {
        self.stage_hot(n) && self.stage_open(n).is_none()
    }

    /// Paints it below the slot.
    pub(super) fn stage_tip(&self, canvas: &Canvas, atlas: &Atlas, tiles: &[Tile]) {
        let new = |tile: &&Tile| matches!(tile.target, Target::Workspace(n) if self.stage_new(n));
        let Some(slot) = tiles.iter().find(new).map(|tile| to_rect(tile.at)) else {
            return;
        };
        if self.stage.grip.held().is_some() || self.stage.grip.lifted().is_some() {
            return;
        }
        let rested = canvas.frame().rested();
        let left = Layer::REST.as_secs_f32() - rested;
        if left > 0.0 {
            let left = Duration::from_secs_f32(left);
            return canvas.request_repaint_after(left);
        }
        let at = slot.left_bottom() + Vec2::new(0.0, 4.0);
        let rect = Rect::from_min_size(at, Vec2::new(Layer::TIP.0, Layer::TIP.1));
        let look = (6.0, Color32::WHITE);
        let painter = canvas.painter(Order::Background);
        atlas.paint(
            &painter,
            Name::Tip,
            (rect.center(), 1.0),
            rect.width(),
            look,
        );
        let line = Stroke::new(1.0, self.ui.theme.border);
        painter.rect_stroke(rect, 6, line, StrokeKind::Inside);
    }
}
