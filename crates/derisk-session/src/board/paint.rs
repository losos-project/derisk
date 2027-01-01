//! Painting the column of cards over the overview.

use derisk_gpui_shell::{overlay::Slot, widgets::WidgetsView};
use derisk_motion::{ease, f};
use derisk_nearest::Nearest;
use derisk_shell::overview::OverviewLayout;
use derisk_shell_ui::{motion, ui::to_rect};
use mcsapi_compositor::{
    GpuiPicture,
    canvas::{
        Canvas, Color32, Id, Order, Painter, Pos2, Radii, Rect, RectShape, Stroke, StrokeKind, Vec2,
    },
};

use super::Layer;
use crate::{
    Session,
    chrome_bar::input::{Placed, Pointer},
    overlay::pasted,
    stage::Cascade,
};

impl Layer {
    /// The corner radius of a card.
    const RADIUS: f32 = 12.0;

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
            column.min + Vec2::new(0.0, slot.top),
            Vec2::new(column.width(), slot.height),
        );
        let part = whole.intersect(column);
        if !part.is_positive() {
            return;
        }
        // Where the column cuts it, it has no corners.
        let corner = |cut: bool| if cut { 0.0 } else { Self::RADIUS };
        let (top, bottom) = (part.top() > whole.top(), part.bottom() < whole.bottom());
        let corners = Radii {
            nw: corner(top),
            ne: corner(top),
            sw: corner(bottom),
            se: corner(bottom),
        };
        let at = |y: f32| (y - column.top()) / picture.size.y;
        let uv = Rect::from_min_max(
            Pos2::new(0.0, at(part.top())),
            Pos2::new(1.0, at(part.bottom())),
        );
        let down = Vec2::new(0.0, rising);
        let shape = RectShape::filled(part.translate(down), corners, Color32::WHITE);
        let painter = painter.with_clip_rect(column);
        painter.rect(shape.with_texture(picture.texture, uv));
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
    pub(crate) fn widgets_chrome(&mut self, canvas: &Canvas) {
        let Some(cascade) = self.stage.cascade else {
            self.stage.widgets = 0;
            return self.board.close();
        };
        let column = to_rect(OverviewLayout::new(self.shell.main_work_area()).widgets);
        self.stage.widgets = self.board.refresh(&self.shell);
        let rises = (0..self.stage.widgets).map(|index| cascade.widget(index));
        let rises: Vec<f64> = rises.collect();
        let after = |at: &f64| -> f32 { (at - cascade.since).nearest() };
        let after: Vec<f32> = rises.iter().map(after).collect();
        let (size, pace) = ((column.width(), column.height()), self.pace());
        self.board
            .ask(&self.shell, &mut self.icons, size, &after, pace);
        let hand = self.hand();
        if let Some(pasted) = pasted(canvas).filter(|_| self.board.typing) {
            self.board.link.input_by(hand, pasted);
        }
        let Some(picture) = self.board.link.picture().cloned() else {
            return;
        };
        let slots = Slot::of::<WidgetsView>(&picture.title);
        for (index, at) in rises.iter().enumerate() {
            let id = WidgetsView::slot(self.board.opening, index);
            if let Some(slot) = slots.iter().find(|slot| slot.id == id) {
                let shown = motion::since(canvas, *at, f(30), ease::OUT);
                let painter = canvas.painter(Order::Background).faded(shown);
                let rising = (Cascade::RISE * (1.0 - shown)).round();
                let line = self.ui.theme.border;
                Layer::card(&painter, column, &picture, slot, rising, line);
            }
        }
        self.widgets_point(canvas, column, &picture);
    }

    /// Gives the window the pointer when it is on the column. A press
    /// anywhere else takes the keyboard from the text fields.
    fn widgets_point(&mut self, canvas: &Canvas, column: Rect, picture: &GpuiPicture) {
        let id = Id::new("derisk-widgets");
        let over = canvas.sense(id, Order::Background, column).owns();
        let mut pointer = Pointer::of(&canvas.frame());
        self.board.blur += u64::from(self.board.typing && !over && !pointer.pressed.is_empty());
        pointer.at = pointer.at.filter(|_| over);
        self.board.link.mark(self.hand());
        let placed = Placed {
            window: picture.window,
            rect: column,
            grab: false,
        };
        let scale = canvas.scale();
        self.board.link.point(scale, placed, &pointer);
    }
}
