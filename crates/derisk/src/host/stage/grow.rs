//! A window picked on the overview growing out of its card.

use derisk::{
    animation::{ease, f},
    motion,
    overview::{Target, Tile},
    ui::to_rect,
};
use mcsapi::WindowId;
use mcsapi_compositor::egui::{self, Color32, Id, LayerId, Order, Painter, Rect, pos2};

use super::{
    atlas::Atlas,
    part::{Card, Name},
};
use crate::host::Session;

impl Session {
    /// Has the window grow out of its card into its frame (54 frames, the
    /// film's camera curve).
    pub(super) fn stage_pick(&mut self, window: WindowId) {
        let tiles = Tile::overview(&self.shell);
        let picked = |tile: &Tile| tile.target == Target::Window(window);
        if let Some(tile) = tiles.into_iter().find(picked) {
            let now = self.motion_now();
            self.stage.grown = Some((window, to_rect(tile.at), None));
            self.window_motion.grow(window, tile.at, now);
            self.move_windows();
        }
    }

    /// After that, the rest of the overview fades back (40 frames,
    /// expo-out) and the picked card fades off the window growing under it
    /// (from 2 to 18 frames), as the film's card grows into the phone.
    pub(super) fn stage_grow(&mut self, ui: &egui::Ui) {
        let ctx = ui.ctx();
        let Some((window, card, at)) = &mut self.stage.grown else {
            return;
        };
        let at = *at.get_or_insert_with(|| motion::now(ctx));
        let (window, card) = (*window, *card);
        let back = motion::since(ctx, at, f(40), ease::OUT);
        let placements = self.shell.placements();
        let placed = placements.iter().find(|p| p.window == window);
        let Some(placed) = placed.filter(|_| back < 1.0) else {
            self.stage.grown = None;
            return;
        };
        let grown = motion::since(ctx, at, f(54), ease::CAM);
        let rect = motion::lerp_rect(card, to_rect(placed.frame), grown);
        let id = Id::new("derisk-overview-grow");
        let painter = ctx.layer_painter(LayerId::new(Order::Background, id));
        self.stage_around(&painter, rect, 1.0 - back);
        let out = motion::since(ctx, at + f64::from(f(2)), f(16), ease::SMOOTH);
        if out < 1.0 {
            let mut painter = painter;
            painter.multiply_opacity(1.0 - out);
            painter.rect_filled(rect, 12, self.ui.theme.surface);
            let (width, _) = Card::new(card.size().into()).size();
            let look = (0.0, Color32::WHITE);
            let atlas = Atlas::of(&self.stage.link);
            let at = (rect.center(), 1.0);
            atlas.paint(&painter, Name::Card(window), at, width, look);
        }
    }

    /// Paints what is left of the overview's backdrop around the window.
    fn stage_around(&self, painter: &Painter, rect: Rect, left: f32) {
        let shown = self.shell.look().overview * left;
        let dim = self.ui.theme.background.gamma_multiply(shown);
        let screen = to_rect(self.shell.work_area());
        for side in [
            Rect::from_min_max(screen.min, pos2(screen.max.x, rect.top())),
            Rect::from_min_max(pos2(screen.min.x, rect.bottom()), screen.max),
            Rect::from_min_max(
                pos2(screen.min.x, rect.top()),
                pos2(rect.left(), rect.bottom()),
            ),
            Rect::from_min_max(
                pos2(rect.right(), rect.top()),
                pos2(screen.max.x, rect.bottom()),
            ),
        ] {
            if side.is_positive() {
                painter.rect_filled(side, 0, dim);
            }
        }
    }
}
