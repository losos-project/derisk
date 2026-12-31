//! Dragging the control pill somewhere else.

use derisk_nearest::Nearest;
use gpui::{Context, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Window};

use crate::{EnhancedAssistanceAction, PillPlace, view::EnhancedAssistanceOverlay};

/// A drag of the pill.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Drag {
    /// Where it was grabbed, from its top left corner.
    grip: (f32, f32),
    /// Where on the screen that was.
    from: Point<Pixels>,
    /// Where it is now, once it has moved.
    at: Option<PillPlace>,
}

impl Drag {
    /// How far the pointer goes before a click becomes a drag.
    const SLACK: f32 = 4.0;
}

impl EnhancedAssistanceOverlay {
    pub(crate) fn grab(&mut self, event: &MouseDownEvent, _: &mut Window, _: &mut Context<Self>) {
        let pill = self.state.pill_rect();
        let (left, top): (f32, f32) = (pill.x.nearest(), pill.y.nearest());
        self.drag = Some(Drag {
            grip: (
                f32::from(event.position.x) - left,
                f32::from(event.position.y) - top,
            ),
            from: event.position,
            at: None,
        });
    }

    pub(crate) fn drag(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some(drag) = &mut self.drag else {
            return;
        };
        let gone = event.position - drag.from;
        let gone = f32::from(gone.x).abs().max(f32::from(gone.y).abs());
        if drag.at.is_none() && gone < Drag::SLACK {
            return;
        }
        let place = self.state.pill_place(
            f32::from(event.position.x) - drag.grip.0,
            f32::from(event.position.y) - drag.grip.1,
        );
        if drag.at.replace(place) != Some(place) {
            self.state.pill = Some(place);
            // Straight there, so that they arrive in the order they happen.
            self.wire.action(EnhancedAssistanceAction::MovePill(place));
            cx.notify();
        }
    }

    pub(crate) fn let_go(&mut self, _: &MouseUpEvent, _: &mut Window, _: &mut Context<Self>) {
        if let Some(place) = self.drag.take().and_then(|drag| drag.at) {
            self.wire.action(EnhancedAssistanceAction::DropPill(place));
        }
    }
}
