//! Painting the notifications' cards on screen and giving them the pointer.

use std::time::Instant;

use derisk::{
    animation::{ease, f},
    motion,
    ui::{NotificationInput, to_rect},
};
use derisk_gpui::{
    cards::{Card, CardsView},
    overlay::Slot,
};
use derisk_settings::BarPosition;
use mcsapi_compositor::{
    GpuiPicture,
    egui::{
        self, Color32, Id, Order, Pos2, Rect, Sense, Stroke, StrokeKind, WidgetInfo, WidgetType,
        epaint::RectShape, pos2, vec2,
    },
};

use super::Layer;
use crate::host::{
    Session,
    chrome_bar::input::{Placed, Pointer},
};

impl Layer {
    /// Between two cards.
    const GAP: f32 = 8.0;
    /// How far from the right a new card slides in.
    const SLIDE: f32 = 32.0;
}

/// A card on screen: its number, where it is, and where in the picture.
type Shown = (u32, Rect, Rect);

impl Session {
    /// Tells the app which notifications to draw, paints their cards as a
    /// column in the output's top-right corner, newest on top, and gives
    /// them the pointer. Do not disturb is read every frame, so turning it on
    /// in Settings hides the banners at once.
    ///
    /// A new card fades in from the screen's edge and the ones under it glide
    /// down to make room; one an app replaces in place keeps its id, and so
    /// its place.
    pub(in crate::host) fn cards_chrome(&mut self, ui: &egui::Ui) {
        self.cards_ask();
        let mut rects = Vec::new();
        if let Some(picture) = self.cards.link.picture().cloned() {
            let slots = Slot::of::<CardsView>(&picture.title);
            let ctx = ui.ctx();
            let output = to_rect(self.shell.output());
            let left = output.right() - Layer::MARGIN - picture.size.x;
            let mut y = self.cards_top() + Layer::MARGIN;
            let mut under = None;
            let cards = self.cards.shown.iter().flat_map(|shown| &shown.list);
            for card in cards {
                let Some(slot) = slots.iter().find(|slot| slot.id == u64::from(card.id)) else {
                    // Not drawn yet.
                    continue;
                };
                // What would start below the screen waits until there is room.
                if y >= output.bottom() {
                    break;
                }
                let part =
                    Rect::from_min_size(pos2(0.0, slot.top), vec2(picture.size.x, slot.height));
                let uv = Rect::from_min_max(
                    pos2(0.0, part.top() / picture.size.y),
                    pos2(1.0, part.bottom() / picture.size.y),
                );
                let shape = |rect| RectShape::filled(rect, 0, Color32::WHITE);
                let paint = |rect| shape(rect).with_texture(picture.texture, uv);
                let (rect, hovered) = self.card_paint(ctx, card, pos2(left, y), part, paint);
                if hovered {
                    under = Some((card.id, rect, part));
                }
                rects.push(rect);
                y = y + slot.height + Layer::GAP;
            }
            self.cards_point(ui, &picture, under);
        }
        self.ui.set_notification_rects(rects);
    }

    /// The bottom of what is along the top edge.
    fn cards_top(&self) -> f32 {
        match self.shell.effects.top_bar.position {
            BarPosition::Top => to_rect(self.shell.bar_area()).bottom(),
            _ => to_rect(self.shell.output()).top(),
        }
    }

    /// Paints one card at `at`, or on its way there. Returns where, and
    /// whether the pointer is on it.
    fn card_paint(
        &self,
        ctx: &egui::Context,
        card: &Card,
        at: Pos2,
        part: Rect,
        picture: impl Fn(Rect) -> RectShape,
    ) -> (Rect, bool) {
        let tokens = mcsapi_components::Tokens::current(ctx);
        let id = Id::new(("derisk-notification", card.id));
        let arrived = motion::appear(ctx, id.with("arrive"), 0.0, f(16), ease::OUT);
        let glide = motion::glide(ctx, id.with("glide"), at, f(14), ease::GLIDE);
        let slide = vec2((1.0 - arrived) * Layer::SLIDE, 0.0);
        let shown = egui::Area::new(id)
            // Above the bars and windows' chrome, below the palette and
            // dialogs, which are Foreground and over.
            .order(Order::Middle)
            .fixed_pos(at + glide + slide)
            .constrain(false)
            .show(ctx, |ui| {
                let (rect, response) = ui.allocate_exact_size(part.size(), Sense::click());
                ui.multiply_opacity(arrived);
                let radius = tokens.card_radius();
                let mut shape = picture(rect);
                shape.corner_radius = radius;
                ui.painter().add(shape);
                let line = Stroke::new(1.0, tokens.border);
                ui.painter()
                    .rect_stroke(rect, radius, line, StrokeKind::Inside);
                response
            })
            .inner;
        shown.widget_info(|| {
            let kind = if card.opens {
                WidgetType::Button
            } else {
                WidgetType::Label
            };
            let label = [&card.summary, &card.body];
            WidgetInfo::labeled(
                kind,
                true,
                label.iter().find(|l| !l.is_empty()).map_or("", |l| l),
            )
        });
        (
            shown.rect,
            shown.contains_pointer() || shown.is_pointer_button_down_on(),
        )
    }

    /// Gives the window the pointer when it is on a card, whose time then
    /// does not run out.
    fn cards_point(&mut self, ui: &egui::Ui, picture: &GpuiPicture, under: Option<Shown>) {
        let mut pointer = ui.input(Pointer::of);
        pointer.at = pointer.at.zip(under).map(|(at, (id, rect, part))| {
            let hover = NotificationInput::Hover(id);
            self.notifications.input(hover, Instant::now());
            at - rect.min.to_vec2() + part.min.to_vec2()
        });
        let placed = Placed {
            window: picture.window,
            rect: Rect::from_min_size(Pos2::ZERO, picture.size),
            grab: false,
        };
        let scale = ui.ctx().pixels_per_point();
        self.cards.link.point(scale, placed, &pointer);
    }
}
