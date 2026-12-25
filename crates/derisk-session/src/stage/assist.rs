//! Snap Assist: after a window is snapped, the others are offered for the
//! space beside it.

use derisk_shell::overview::{Act, Target, Tile};
use derisk_shell_ui::ui::to_rect;
use mcsapi_compositor::canvas::{Canvas, Color32, Id, Order, Stroke, StrokeKind};

use super::{
    atlas::Atlas,
    part::{Card, Name},
};
use crate::{Session, chrome_bar::input::Pointer};

impl Session {
    /// Paints the offers, and snaps the one that is picked.
    pub(super) fn stage_assist(&mut self, canvas: &Canvas) -> Vec<Tile> {
        let Some(assist) = self.shell.snap_assist() else {
            self.stage.offers.drop_all();
            return Vec::new();
        };
        let area = to_rect(assist.frame);
        let tiles = Tile::offers(&self.shell);
        let theme = self.ui.theme;
        let shown = self.shell.look().snap_assist;
        self.ui.frost(area, 12, shown);
        let painter = canvas.painter(Order::Background);
        painter.rect_filled(area, 12, theme.background.gamma_multiply(shown));
        let id = Id::new("derisk-assist");
        let over = canvas.sense(id, Order::Background, area).owns();
        let mut finger = Pointer::of(&canvas.frame()).finger(0.0);
        finger.at = finger.at.filter(|_| over);
        finger.pressed = finger.pressed.filter(|_| over);
        let mut act = self.stage.offers.follow(&self.shell, &tiles, finger);
        let atlas = Atlas::of(&self.stage.link);
        for tile in &tiles {
            if self.stage_name(canvas, tile) {
                act = Some(Act::Pick(tile.target));
            }
            let rect = to_rect(tile.at);
            let hovered = self.stage.offers.over() == Some(tile.target);
            let line = if hovered { theme.accent } else { theme.border };
            painter.rect_filled(rect, 10, theme.surface);
            let line = Stroke::new(1.5, line);
            painter.rect_stroke(rect, 10, line, StrokeKind::Inside);
            if let Target::Offer(window, _) = tile.target {
                let (width, _) = Card::new(rect.size()).size();
                let look = (0.0, Color32::WHITE);
                let at = (rect.center(), 1.0);
                atlas.paint(&painter, Name::Card(window), at, width, look);
            }
        }
        if let Some(act) = act {
            self.stage_act(act);
        }
        tiles
    }
}
