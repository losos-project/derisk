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
    GpuiPicture, accesskit,
    canvas::{Canvas, Color32, Id, Order, Pos2, Rect, RectShape, Stroke, StrokeKind, Vec2},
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
    pub(in crate::host) fn cards_chrome(&mut self, canvas: &Canvas) {
        self.cards_ask();
        let mut rects = Vec::new();
        if let Some(picture) = self.cards.link.picture().cloned() {
            let slots = Slot::of::<CardsView>(&picture.title);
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
                let part = Rect::from_min_size(
                    Pos2::new(0.0, slot.top),
                    Vec2::new(picture.size.x, slot.height),
                );
                let uv = Rect::from_min_max(
                    Pos2::new(0.0, part.top() / picture.size.y),
                    Pos2::new(1.0, part.bottom() / picture.size.y),
                );
                let shape = |rect| RectShape::filled(rect, 0, Color32::WHITE);
                let paint = |rect| shape(rect).with_texture(picture.texture, uv);
                let (rect, hovered) =
                    self.card_paint(canvas, card, Pos2::new(left, y), part, paint);
                if hovered {
                    under = Some((card.id, rect, part));
                }
                rects.push(rect);
                y = y + slot.height + Layer::GAP;
            }
            self.cards_point(canvas, &picture, under);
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
        canvas: &Canvas,
        card: &Card,
        at: Pos2,
        part: Rect,
        picture: impl Fn(Rect) -> RectShape,
    ) -> (Rect, bool) {
        let tokens = self.ui.tokens;
        let id = Id::new(("derisk-notification", card.id));
        let arrived = motion::appear(canvas, id.with("arrive"), 0.0, f(16), ease::OUT);
        let glide = motion::glide(canvas, id.with("glide"), at, f(14), ease::GLIDE);
        let slide = Vec2::new((1.0 - arrived) * Layer::SLIDE, 0.0);
        let rect = Rect::from_min_size(at + glide + slide, part.size());
        // Above the bars and windows' chrome, below the palette and dialogs,
        // which are Foreground and over.
        let touch = canvas.sense(id, Order::Middle, rect);
        let painter = canvas.painter(Order::Middle).faded(arrived);
        let radius = f32::from(tokens.radius) + 2.0;
        let mut shape = picture(rect);
        shape.radii = radius.into();
        painter.rect(shape);
        let line = Stroke::new(1.0, tokens.border.into());
        painter.rect_stroke(rect, radius, line, StrokeKind::Inside);
        let label = [&card.summary, &card.body];
        let label = label.iter().find(|l| !l.is_empty());
        canvas.name(id, rect, accesskit::Role::Label, label.map_or("", |l| l));
        (rect, touch.owns())
    }

    /// Gives the window the pointer when it is on a card, whose time then
    /// does not run out.
    fn cards_point(&mut self, canvas: &Canvas, picture: &GpuiPicture, under: Option<Shown>) {
        let mut pointer = Pointer::of(&canvas.frame());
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
        let scale = canvas.scale();
        self.cards.link.point(scale, placed, &pointer);
    }
}
