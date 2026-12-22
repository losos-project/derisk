//! Painting the column of cards over the overview.

use derisk::{
    animation::{ease, f},
    motion,
    overview::OverviewLayout,
    ui::to_rect,
};
use derisk_gpui::{overlay::Slot, widgets::WidgetsView};
use mcsapi_compositor::{
    GpuiPicture,
    egui::{
        self, Color32, CornerRadius, Id, Painter, Rect, Sense, Stroke, StrokeKind,
        epaint::RectShape, pos2, vec2,
    },
};

use super::Layer;
use crate::host::{
    Session,
    chrome_bar::input::{Placed, Pointer},
    overlay::pasted,
    stage::Cascade,
};

impl Layer {
    /// The corner radius of a card.
    const RADIUS: u8 = 12;

    /// Paints what is seen of the card at `slot` in the column `column`,
    /// `rising` below its place.
    fn card(
        painter: &Painter,
        column: Rect,
        picture: &GpuiPicture,
        slot: &Slot,
        rising: f32,
        line: Color32,
    ) {
        let whole = Rect::from_min_size(
            column.min + vec2(0.0, slot.top),
            vec2(column.width(), slot.height),
        );
        let part = whole.intersect(column);
        if !part.is_positive() {
            return;
        }
        // Where the column cuts it, it has no corners.
        let corner = |cut: bool| if cut { 0 } else { Self::RADIUS };
        let (top, bottom) = (part.top() > whole.top(), part.bottom() < whole.bottom());
        let corners = CornerRadius {
            nw: corner(top),
            ne: corner(top),
            sw: corner(bottom),
            se: corner(bottom),
        };
        let at = |y: f32| (y - column.top()) / picture.size.y;
        let uv = Rect::from_min_max(pos2(0.0, at(part.top())), pos2(1.0, at(part.bottom())));
        let down = vec2(0.0, rising);
        let shape = RectShape::filled(part.translate(down), corners, Color32::WHITE);
        let painter = painter.with_clip_rect(column);
        painter.add(shape.with_texture(picture.texture, uv));
        let line = Stroke::new(1.0, line);
        painter.rect_stroke(
            whole.translate(down),
            Self::RADIUS,
            line,
            StrokeKind::Inside,
        );
    }
}

impl Session {
    /// Shows the cards while the overview is open. Called with the chrome,
    /// every frame.
    pub(in crate::host) fn widgets_chrome(&mut self, ui: &egui::Ui) {
        let Some(cascade) = self.stage.cascade else {
            self.stage.widgets = 0;
            return self.board.close();
        };
        let ctx = ui.ctx();
        let column = to_rect(OverviewLayout::new(self.shell.work_area()).widgets);
        self.stage.widgets = self.board.refresh(&self.shell);
        let rises = (0..self.stage.widgets).map(|index| cascade.widget(index));
        let rises: Vec<f64> = rises.collect();
        let after = |at: &f64| (at - cascade.since) as f32;
        let after: Vec<f32> = rises.iter().map(after).collect();
        let (size, pace) = ((column.width(), column.height()), self.pace());
        self.board
            .ask(&self.shell, &mut self.icons, size, &after, pace);
        let hand = self.hand();
        if let Some(pasted) = pasted(ui).filter(|_| self.board.typing) {
            self.board.link.input_by(hand, pasted);
        }
        let Some(picture) = self.board.link.picture().cloned() else {
            return;
        };
        let slots = Slot::of::<WidgetsView>(&picture.title);
        for (index, at) in rises.iter().enumerate() {
            let id = WidgetsView::slot(self.board.opening, index);
            if let Some(slot) = slots.iter().find(|slot| slot.id == id) {
                let risen = motion::since(ctx, *at, f(30), ease::OUT);
                let mut painter = ui.painter().clone();
                painter.multiply_opacity(risen);
                let rising = (Cascade::RISE * (1.0 - risen)).round();
                let line = self.ui.theme.border;
                Layer::card(&painter, column, &picture, slot, rising, line);
            }
        }
        self.widgets_point(ui, column, &picture);
    }

    /// Gives the window the pointer when it is on the column. A press
    /// anywhere else takes the keyboard from the text fields.
    fn widgets_point(&mut self, ui: &egui::Ui, column: Rect, picture: &GpuiPicture) {
        let id = Id::new("derisk-widgets");
        let on = ui.interact(column, id, Sense::click_and_drag());
        let over = on.contains_pointer() || on.is_pointer_button_down_on();
        let mut pointer = ui.input(Pointer::of);
        self.board.blur += u64::from(self.board.typing && !over && !pointer.pressed.is_empty());
        pointer.at = pointer.at.filter(|_| over);
        self.board.link.mark(self.hand());
        let placed = Placed {
            window: picture.window,
            rect: column,
            grab: false,
        };
        let scale = ui.ctx().pixels_per_point();
        self.board.link.point(scale, placed, &pointer);
    }
}
