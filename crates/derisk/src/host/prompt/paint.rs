//! Painting the palette's card around what its window drew.

use derisk::{
    animation::{DOT, ease, f},
    motion,
    prompt::Prompt,
    ui::to_rect,
};
use mcsapi_compositor::egui::{
    self, Color32, Id, Order, Pos2, Rect, Sense, Stroke, StrokeKind, TextureId, UiBuilder,
    epaint::{RectShape, Shadow},
    pos2, vec2,
};

use super::motion::Card;
use crate::host::{
    Session,
    chrome_bar::input::{Placed, Pointer},
    overlay::pasted,
};

impl Session {
    /// Shows the palette while it is open. Called with the chrome, every
    /// frame.
    pub(in crate::host) fn palette_chrome(&mut self, ui: &egui::Ui) {
        let ctx = ui.ctx();
        if !self.shell.palette_visible() {
            self.palette.early.clear();
            return self.palette_ask();
        }
        self.palette_opens(ctx);
        self.palette_ask();
        self.palette.catch_up();
        if let Some(text) = self.palette.copied.take() {
            ctx.copy_text(text);
        }
        let hand = self.hand();
        if let Some(pasted) = pasted(ui) {
            self.palette.input(pasted, hand);
        }
        let Some(card) = self.palette_motion(ctx) else {
            return;
        };
        if self.palette_backdrop(ctx, card) {
            return self.dispatch(vec![Prompt::CLOSE]);
        }
        let screen = to_rect(self.shell.output());
        let picture = self.palette.picture();
        let picture = picture.map(|p| (p.texture, p.window, p.size));
        let size = picture.map_or(egui::Vec2::ZERO, |(_, _, size)| size);
        let bar = self.shell.profile().top_bar as f32;
        let top = screen.top() + (screen.height() * 0.14).max(bar + 16.0);
        let place = pos2(screen.center().x - size.x / 2.0, top);
        let whole = Rect::from_min_size(place.round(), size);
        let over = self.palette_card(ctx, card, whole, picture.map(|(texture, ..)| texture));
        let Some((_, window, _)) = picture else {
            return;
        };
        let mut pointer = ui.input(Pointer::of);
        pointer.at = pointer.at.filter(|_| over);
        self.palette.mark(hand);
        let placed = Placed {
            window,
            rect: whole,
            grab: false,
        };
        let scale = ctx.pixels_per_point();
        self.palette.link.point(scale, placed, &pointer);
    }

    /// Dims the desktop. Returns whether that was clicked, which closes the
    /// palette.
    fn palette_backdrop(&self, ctx: &egui::Context, card: Card) -> bool {
        let screen = to_rect(self.shell.output());
        egui::Area::new(Id::new("derisk-palette-backdrop"))
            .order(Order::Middle)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (rect, response) = ui.allocate_exact_size(screen.size(), Sense::click());
                let dim = card.shown * (1.0 - card.folded());
                let black = Color32::from_black_alpha(110).gamma_multiply(dim);
                ui.painter().rect_filled(rect, 0, black);
                response.clicked()
            })
            .inner
    }

    /// Paints the card, which rests at `whole`, and what is in it. Returns
    /// whether the pointer is the card's.
    fn palette_card(
        &mut self,
        ctx: &egui::Context,
        card: Card,
        whole: Rect,
        contents: Option<TextureId>,
    ) -> bool {
        let theme = self.ui.theme;
        // It eases to its new height as rows come and go.
        let id = Id::new("derisk-palette-height");
        let height = motion::tween(ctx, id, whole.height(), f(16), ease::OUT);
        let rest = Rect::from_min_size(whole.min, vec2(whole.width(), height));
        // From the search button (or a dot in the card's middle).
        let (_, button) = self.palette.opened;
        let dot = || Rect::from_center_size(rest.center(), vec2(DOT, DOT));
        let start = button.unwrap_or_else(dot);
        let mut rect = motion::lerp_rect(start, rest, card.grown);
        let mut radius = 8.0 + (14.0 - 8.0) * card.grown;
        let mut shown = card.shown;
        if let Some(fold) = card.fold {
            rect = fold.rect;
            radius += (DOT / 2.0 - radius) * fold.done;
            shown *= fold.left;
        }
        self.palette.card = contents.map(|_| rect);
        egui::Area::new(Id::new("derisk-palette"))
            .order(Order::Foreground)
            .fixed_pos(rest.min)
            .constrain(false)
            .show(ctx, |ui| {
                let left = 1.0 - card.folded();
                let shadow = Shadow {
                    offset: [0, 12],
                    blur: 40,
                    spread: 0,
                    color: Color32::from_black_alpha(140).gamma_multiply(card.grown * left),
                };
                let (space, response) = ui.allocate_exact_size(rest.size(), Sense::click());
                let ui = ui.new_child(UiBuilder::new().max_rect(space));
                let painter = ui.painter().with_clip_rect(ctx.content_rect());
                painter.add(shadow.as_shape(rect, radius));
                painter.rect_filled(rect, radius, theme.surface);
                if let Some(texture) = contents {
                    // Only what is inside the card on its way.
                    let part = rect.intersect(whole);
                    let uv = |at: Pos2| ((at - whole.min) / whole.size()).to_pos2();
                    let uv = Rect::from_min_max(uv(part.min), uv(part.max));
                    let tint = Color32::from_white_alpha((shown * 255.0).round() as u8);
                    let picture = RectShape::filled(part, radius, tint);
                    painter.add(picture.with_texture(texture, uv));
                }
                let line = Stroke::new(left, theme.border);
                painter.rect_stroke(rect, radius, line, StrokeKind::Inside);
                // Folding, the accent floods it until it is the dot.
                if let Some(fold) = card.fold {
                    painter.rect_filled(rect, radius, theme.accent.gamma_multiply(fold.flood));
                }
                // While it grows, the button's outline grows with it into
                // the field.
                if card.grown < 1.0 {
                    let field = Rect::from_min_size(
                        rest.min + vec2(10.0, 10.0),
                        vec2(rest.width() - 20.0, 36.0),
                    );
                    painter.rect_stroke(
                        motion::lerp_rect(start.expand(3.0), field, card.grown),
                        11.0 - 3.0 * card.grown,
                        Stroke::new(2.5, theme.accent.gamma_multiply(1.0 - card.shown)),
                        StrokeKind::Inside,
                    );
                }
                response.contains_pointer() || response.is_pointer_button_down_on()
            })
            .inner
    }
}
