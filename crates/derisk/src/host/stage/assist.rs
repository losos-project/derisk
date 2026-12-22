//! Snap Assist: after a window is snapped, the others are offered for the
//! space beside it.

use derisk::{overview::Tile, ui::to_rect};
use mcsapi_compositor::egui::{self, Color32, Id, Sense, Stroke, StrokeKind};

use super::{
    atlas::Atlas,
    part::{Card, Name},
};
use crate::host::{Session, chrome_bar::input::Pointer};

impl Session {
    /// Paints the offers, and snaps the one that is picked.
    pub(super) fn stage_assist(&mut self, ui: &egui::Ui) -> Vec<Tile> {
        let Some(assist) = self.shell.snap_assist() else {
            self.stage.offers.drop_all();
            return Vec::new();
        };
        let area = to_rect(assist.frame);
        let tiles = Tile::offers(&self.shell);
        let theme = self.ui.theme;
        let shown = self.shell.look().snap_assist;
        self.ui.frost(area, 12, shown);
        let painter = ui.painter();
        painter.rect_filled(area, 12, theme.background.gamma_multiply(shown));
        let on = ui.interact(area, Id::new("derisk-assist"), Sense::click());
        let over = on.contains_pointer() || on.is_pointer_button_down_on();
        let mut finger = ui.input(Pointer::of).finger(0.0);
        finger.at = finger.at.filter(|_| over);
        finger.pressed = finger.pressed.filter(|_| over);
        let act = self.stage.offers.follow(&self.shell, &tiles, finger);
        let atlas = Atlas::of(&self.stage.link);
        for tile in &tiles {
            self.stage_name(ui, tile);
            let rect = to_rect(tile.at);
            let hovered = self.stage.offers.over() == Some(tile.target);
            let line = if hovered { theme.accent } else { theme.border };
            painter.rect_filled(rect, 10, theme.surface);
            let line = Stroke::new(1.5, line);
            painter.rect_stroke(rect, 10, line, StrokeKind::Inside);
            if let derisk::overview::Target::Offer(window, _) = tile.target {
                let (width, _) = Card::new(rect.size().into()).size();
                let look = (0.0, Color32::WHITE);
                let at = (rect.center(), 1.0);
                atlas.paint(painter, Name::Card(window), at, width, look);
            }
        }
        if let Some(act) = act {
            self.stage_act(act);
        }
        tiles
    }
}
