//! Putting the bar together.

use derisk_bar::{Drag, Press};
use gpui::DispatchPhase;
use gpui::{
    Context, IntoElement, MouseMoveEvent, MouseUpEvent, ParentElement, Render, Styled, Window,
    canvas, div, px,
};
use mcsapi_components_gpui::Tokens;

use super::{Bar, parts::Parts};
use crate::frame::Frame;

impl Render for Bar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = Tokens::get(cx);
        let parts = Parts { tokens };
        // Lifted to the surface colour while a window has focus, as the
        // shell's own bar was, since windows draw no title bars.
        let fill = if self.bar.focused.is_some() {
            tokens.card
        } else {
            tokens.background
        };
        let view = cx.entity();
        // The drag goes on after the pointer leaves the bar, so it is
        // followed here, over the whole window, not on the title.
        let follow = canvas(
            |_, _, _| (),
            move |_, (), window, _| {
                let moved = view.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                    if phase == DispatchPhase::Bubble {
                        let (x, y) = Self::whole(event.position);
                        moved.update(cx, |this, cx| this.drag(Drag::Move, x, y, cx));
                    }
                });
                let released = view.clone();
                window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                    if phase == DispatchPhase::Bubble {
                        let (x, y) = Self::whole(event.position);
                        released.update(cx, |this, cx| this.drag(Drag::End, x, y, cx));
                    }
                });
            },
        )
        .absolute()
        .size_full();
        Frame::root(cx)
            .bg(fill)
            .flex_row()
            .items_center()
            .gap(px(12.0))
            .px(px(10.0))
            .text_size(px(13.0))
            .child(follow)
            .child(self.left(&parts, cx))
            .child(div().flex_1())
            .child(self.right(&parts, cx))
    }
}

impl Bar {
    /// Follows a drag of the title: a step of it, if one is on.
    fn drag(&mut self, drag: Drag, x: i32, y: i32, cx: &mut Context<Self>) {
        if !self.dragging {
            return;
        }
        self.dragging = drag != Drag::End;
        self.press(Press::Title { drag, x, y }, cx);
    }
}
