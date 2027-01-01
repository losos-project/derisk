//! What a key just did, over everything for a moment: GPUI draws it, and it
//! is painted here in the lower middle of the screen.

use std::time::Instant;

use derisk_gpui_shell::osd::{OsdView, Told};
use derisk_motion::{ease, f};
use derisk_shell_ui::{motion, ui::to_rect};
use mcsapi_compositor::canvas::{Canvas, Color32, Id, Order, Pos2, Rect, RectShape};

use super::{
    Session,
    chrome_bar::input::{Placed, Pointer},
    overlay::Link,
};

/// The session's part of it.
#[derive(Default)]
pub(super) struct Layer {
    link: Link<OsdView>,
    /// What it says, and since when it is on the screen: a slow computer
    /// must not take it away before it was there.
    told: Option<(Told, Option<Instant>)>,
    /// Whether it is up. It then shows what it said before until GPUI wrote
    /// the new text, so a key held down does not make it blink.
    up: bool,
}

impl Layer {
    /// The window GPUI draws it in.
    pub(super) fn link(&mut self) -> &mut Link<OsdView> {
        &mut self.link
    }

    /// Says `told`, or nothing.
    fn tell(&mut self, told: Option<Told>) {
        self.link.show(told.clone());
        self.up &= told.is_some();
        self.told = told.map(|told| (told, None));
    }

    /// Whether it went at `now`, its time being up.
    fn expire(&mut self, now: Instant) -> bool {
        let since = self.told.as_ref().and_then(|(_, since)| *since);
        let over = since.is_some_and(|since| now.duration_since(since) >= OsdView::stays());
        if over {
            self.tell(None);
        }
        over
    }
}

impl Session {
    /// Says which layout the keyboard types now.
    pub(super) fn layout_switched(&mut self, name: &str) {
        self.tell(Told::new("input-keyboard", name));
    }

    /// Says `told` for a moment, in place of what it said before. The lock
    /// screen covers it, and says what it has to itself.
    pub(super) fn tell(&mut self, told: Told) {
        if !self.lock.is_locked() {
            self.osd.tell(Some(told));
            self.redraw = true;
        }
    }

    /// Takes it away once its time is up.
    pub(super) fn tick_osd(&mut self) {
        self.redraw |= self.osd.expire(Instant::now());
    }

    /// Paints it, once GPUI wrote it.
    pub(super) fn osd_chrome(&mut self, canvas: &Canvas) {
        let Some((told, since)) = &mut self.osd.told else {
            return;
        };
        let Some(picture) = self.osd.link.picture().cloned() else {
            return;
        };
        let written = picture.title == OsdView::title(told);
        if !written && !self.osd.up {
            return;
        }
        self.osd.up = true;
        let screen = to_rect(self.shell.output());
        // Clear of a bar at the bottom.
        let min = Pos2::new(
            screen.center().x - picture.size.x / 2.0,
            screen.bottom() - 96.0 - picture.size.y,
        );
        let rect = Rect::from_min_size(min.round(), picture.size);
        let shown = motion::appear(canvas, Id::new("derisk-osd"), 0.0, f(8), ease::OUT);
        // The first frame of it is transparent, and may be the only one in a
        // second on a computer without a graphics card.
        if written && shown >= 1.0 {
            since.get_or_insert_with(Instant::now);
        }
        let tint = Color32::WHITE.gamma_multiply(shown);
        let card = RectShape::filled(rect, self.ui.tokens.radius, tint);
        canvas
            .painter(Order::Top)
            .rect(card.with_texture(picture.texture, Rect::WHOLE));
        let placed = Placed {
            window: picture.window,
            rect,
            grab: false,
        };
        let scale = canvas.scale();
        self.osd.link.point(scale, placed, &Pointer::default());
    }
}

#[cfg(test)]
mod tests;
