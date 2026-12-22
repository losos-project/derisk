//! The current workspace's windows, side by side.

use derisk::{
    animation::f,
    motion,
    overview::{Target, Tile},
    ui::to_rect,
};
use mcsapi::WindowId;
use mcsapi_compositor::egui::{
    self, Color32, Id, LayerId, Order, Painter, Rect, Stroke, StrokeKind, TextureId, Vec2,
    epaint::RectShape, pos2,
};

use super::{
    Layer,
    atlas::Atlas,
    part::{Card, Name},
};
use crate::host::Session;

impl Session {
    /// The window as it is, when nothing on screen covers it (it would show
    /// in the window's place) and it isn't minimized.
    pub(super) fn stage_picture(&self, window: WindowId) -> Option<(TextureId, Rect)> {
        let pictures = self.stage.pictures.as_ref()?;
        if self.shell.is_minimized(window) {
            return None;
        }
        let placements = self.shell.placements();
        let at = placements.iter().position(|p| p.window == window)?;
        let frame = to_rect(placements[at].frame);
        let mut above = placements[at + 1..].iter();
        let covered = above.any(|p| to_rect(p.frame).intersects(frame));
        (!covered).then(|| (pictures.texture, pictures.uv(frame)))
    }

    /// Paints a window's card, which rests at `whole`.
    pub(super) fn stage_window(
        &self,
        ui: &egui::Ui,
        painter: &Painter,
        atlas: &Atlas,
        window: WindowId,
        whole: Rect,
    ) {
        let theme = self.ui.theme;
        let scale = 1.0 - 0.025 * self.stage_dip(ui, window);
        let rect = Rect::from_center_size(whole.center(), whole.size() * scale);
        let lifted = self.stage.grip.lifted();
        let left = if lifted == Some(window) { 0.4 } else { 1.0 };
        let picture = self.stage_picture(window);
        let fill = match picture {
            Some(_) => Color32::WHITE,
            None if self.shell.is_minimized(window) => theme.background,
            None => theme.surface,
        };
        let card = RectShape::filled(rect, 12, fill.gamma_multiply(left));
        painter.add(match picture {
            Some((texture, uv)) => card.with_texture(texture, uv),
            None => card,
        });
        let hovered = self.stage.grip.over() == Some(Target::Window(window));
        let line = if hovered && lifted.is_none() {
            Stroke::new(2.0, theme.accent)
        } else {
            Stroke::new(1.0, theme.border)
        };
        painter.rect_stroke(rect, 12, line, StrokeKind::Inside);
        if picture.is_some() {
            // Over the picture's lower edge, where it reads on any content.
            let (width, height) = Layer::pill(whole.size());
            let at = pos2(rect.center().x, rect.bottom() - 8.0 - height / 2.0);
            let look = (height / 2.0, Color32::WHITE.gamma_multiply(0.92));
            atlas.paint(painter, Name::Pill(window), (at, 1.0), width, look);
        } else {
            let (width, _) = Card::new(whole.size().into()).size();
            let look = (0.0, Color32::WHITE.gamma_multiply(left));
            let at = (rect.center(), scale);
            atlas.paint(painter, Name::Card(window), at, width, look);
        }
    }

    /// Pressed, a card dips and comes back (12 frames): how far it is down.
    fn stage_dip(&self, ui: &egui::Ui, window: WindowId) -> f32 {
        let pressed = self.stage.pressed.filter(|(p, _)| *p == window);
        let Some((_, at)) = pressed.filter(|_| motion::enabled(ui.ctx())) else {
            return 0.0;
        };
        let t = (motion::now(ui.ctx()) - at) as f32 / f(6);
        if t < 2.0 {
            ui.ctx().request_repaint();
        }
        (1.0 - (t - 1.0).abs()).max(0.0)
    }

    /// The lifted window follows the pointer, shrunk to a thumbnail.
    pub(super) fn stage_ghost(&self, ui: &egui::Ui, atlas: &Atlas, tiles: &[Tile]) {
        let Some(window) = self.stage.grip.lifted() else {
            return;
        };
        let lifted = |tile: &&Tile| tile.target == Target::Window(window);
        let tile = tiles.iter().find(lifted).map(|tile| to_rect(tile.at));
        let pointer = ui.input(|input| input.pointer.latest_pos());
        let Some((tile, at)) = tile.zip(pointer) else {
            return;
        };
        let size: Vec2 = Layer::ghost(tile.size());
        let rect = Rect::from_center_size(at, size);
        let id = Id::new("derisk-overview-drag");
        let painter = ui.ctx().layer_painter(LayerId::new(Order::Foreground, id));
        let theme = self.ui.theme;
        painter.rect_filled(rect, 8, theme.surface.gamma_multiply(0.9));
        let look = (8.0, Color32::WHITE.gamma_multiply(0.9));
        atlas.paint(&painter, Name::Ghost(window), (at, 1.0), size.x, look);
        let line = Stroke::new(2.0, theme.accent);
        painter.rect_stroke(rect, 8, line, StrokeKind::Inside);
    }
}
