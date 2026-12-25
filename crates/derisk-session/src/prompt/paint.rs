//! Painting the palette's card around what its window drew.

use derisk_motion::{DOT, ease, f};
use derisk_nearest::Nearest;
use derisk_shell::prompt::Prompt;
use derisk_shell_ui::{motion, ui::to_rect};
use mcsapi_compositor::canvas::{
    Canvas, Color32, Id, Order, Pos2, Rect, RectShape, Shadow, Stroke, StrokeKind, TextureId, Vec2,
};

use super::motion::Card;
use crate::{
    Session,
    chrome_bar::input::{Placed, Pointer},
    overlay::pasted,
};

impl Session {
    /// Shows the palette while it is open. Called with the chrome, every
    /// frame.
    pub(crate) fn palette_chrome(&mut self, canvas: &Canvas) {
        if !self.shell.palette_visible() {
            self.palette.early.clear();
            return self.palette_ask();
        }
        self.palette_opens(canvas);
        self.palette_ask();
        self.palette.catch_up();
        let hand = self.hand();
        if let Some(pasted) = pasted(canvas) {
            self.palette.input(pasted, hand);
        }
        let Some(card) = self.palette_motion(canvas) else {
            return;
        };
        if self.palette_backdrop(canvas, card) {
            return self.dispatch(vec![Prompt::CLOSE]);
        }
        let screen = to_rect(self.shell.output());
        let picture = self.palette.picture();
        let picture = picture.map(|p| (p.texture, p.window, p.size));
        let size = picture.map_or(Vec2::ZERO, |(_, _, size)| size);
        let place = Pos2::new(screen.center().x - size.x / 2.0, self.palette_top(screen));
        let whole = Rect::from_min_size(place.round(), size);
        let over = self.palette_card(canvas, card, whole, picture.map(|(texture, ..)| texture));
        let Some((_, window, _)) = picture else {
            return;
        };
        let mut pointer = Pointer::of(&canvas.frame());
        pointer.at = pointer.at.filter(|_| over);
        self.palette.link.mark(hand);
        let placed = Placed {
            window,
            rect: whole,
            grab: false,
        };
        let scale = canvas.scale();
        self.palette.link.point(scale, placed, &pointer);
    }

    /// Where the top of the card is on `screen`.
    pub(super) fn palette_top(&self, screen: Rect) -> f32 {
        let bar: f32 = self.shell.profile().top_bar.nearest();
        screen.top() + (screen.height() * 0.14).max(bar + 16.0)
    }

    /// Dims the desktop. Returns whether that was clicked, which closes the
    /// palette.
    fn palette_backdrop(&self, canvas: &Canvas, card: Card) -> bool {
        let screen = to_rect(self.shell.output());
        let id = Id::new("derisk-palette-backdrop");
        let dim = card.shown * (1.0 - card.folded());
        let black = Color32::from_black_alpha(110).gamma_multiply(dim);
        canvas.painter(Order::Middle).rect_filled(screen, 0, black);
        canvas.sense(id, Order::Middle, screen).clicked
    }

    /// Paints the card, which rests at `whole`, and what is in it. Returns
    /// whether the pointer is the card's.
    fn palette_card(
        &mut self,
        canvas: &Canvas,
        card: Card,
        whole: Rect,
        contents: Option<TextureId>,
    ) -> bool {
        let theme = self.ui.theme;
        // It eases to its new height as rows come and go.
        let id = Id::new("derisk-palette-height");
        let height = motion::tween(canvas, id, whole.height(), f(16), ease::OUT);
        let resting = Rect::from_min_size(whole.min, Vec2::new(whole.width(), height));
        // From the search button (or a dot in the card's middle).
        let (_, button) = self.palette.opened;
        let dot = || Rect::from_center_size(resting.center(), Vec2::new(DOT, DOT));
        let start = button.unwrap_or_else(dot);
        let mut rect = motion::lerp_rect(start, resting, card.grown);
        let mut radius = 8.0 + (14.0 - 8.0) * card.grown;
        let mut shown = card.shown;
        if let Some(fold) = card.fold {
            rect = fold.rect;
            radius += (DOT / 2.0 - radius) * fold.done;
            shown *= fold.left;
        }
        self.palette.card = contents.map(|_| rect);
        let left = 1.0 - card.folded();
        let shadow = Shadow {
            offset: Vec2::new(0.0, 12.0),
            blur: 40.0,
            color: Color32::from_black_alpha(140).gamma_multiply(card.grown * left),
        };
        let painter = canvas.painter(Order::Foreground);
        painter.rect(shadow.as_shape(rect, radius));
        painter.rect_filled(rect, radius, theme.surface);
        if let Some(texture) = contents {
            // Only what is inside the card on its way.
            let part = rect.intersect(whole);
            let uv = |at: Pos2| ((at - whole.min) / whole.size()).to_pos2();
            let uv = Rect::from_min_max(uv(part.min), uv(part.max));
            let tint = Color32::from_white_alpha((shown * 255.0).round().nearest());
            let picture = RectShape::filled(part, radius, tint);
            painter.rect(picture.with_texture(texture, uv));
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
                resting.min + Vec2::new(10.0, 10.0),
                Vec2::new(resting.width() - 20.0, 36.0),
            );
            painter.rect_stroke(
                motion::lerp_rect(start.expand(3.0), field, card.grown),
                11.0 - 3.0 * card.grown,
                Stroke::new(2.5, theme.accent.gamma_multiply(1.0 - card.shown)),
                StrokeKind::Inside,
            );
        }
        canvas
            .sense(Id::new("derisk-palette"), Order::Foreground, resting)
            .owns()
    }
}
