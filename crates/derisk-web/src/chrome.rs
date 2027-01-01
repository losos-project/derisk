//! A window's frame: its title bar to move it by, the close button and the
//! corner to resize it from.

use gpui::{
    Context, InteractiveElement as _, IntoElement, MouseButton, MouseDownEvent, ParentElement as _,
    Pixels, Size, StatefulInteractiveElement as _, Styled as _, div, point,
    prelude::FluentBuilder as _, px,
};
use mcsapi_components_gpui::{Measure, Tokens};

use crate::{
    Desktop,
    hosted::{Drag, Hosted},
};

impl Desktop {
    pub(crate) fn chrome(
        hosted: &Hosted,
        phone: bool,
        area: Size<Pixels>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let t = Tokens::get(cx);
        let id = hosted.id;
        let (origin, size) = if phone {
            (point(px(0.0), px(0.0)), area)
        } else {
            hosted.within(area)
        };
        let title = div()
            .flex_none()
            .h(px(Hosted::TITLE))
            .flex()
            .items_center()
            .justify_between()
            .pl(Measure::space(12.0))
            .pr(Measure::space(4.0))
            .bg(t.card)
            .border_b_1()
            .border_color(t.border)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    if let Some(w) = this.windows.iter().find(|w| w.id == id) {
                        let grab = point(
                            event.position.x - w.origin.x,
                            event.position.y - Self::bar() - w.origin.y,
                        );
                        this.drag = Some(Drag::Move { id, grab });
                    }
                    cx.notify();
                }),
            )
            .child(
                div()
                    .text_size(Measure::text(13.0))
                    .child(hosted.program.title()),
            )
            .child(
                div()
                    .id(("close", id))
                    .size(px(26.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(t.radius)
                    .cursor_pointer()
                    .hover(move |style| style.bg(t.hover))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(move |this, _, _, cx| this.close(id, cx)))
                    .child("×"),
            );
        let grip = div()
            .absolute()
            .right_0()
            .bottom_0()
            .size(px(16.0))
            .cursor_nwse_resize()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    if let Some(w) = this.windows.iter().find(|w| w.id == id) {
                        let grab = point(
                            event.position.x - w.origin.x - w.size.width,
                            event.position.y - Self::bar() - w.origin.y - w.size.height,
                        );
                        this.drag = Some(Drag::Resize { id, grab });
                    }
                    cx.stop_propagation();
                }),
            );
        div()
            .id(("window", id))
            .absolute()
            // Without this the windows underneath hear the clicks too.
            .occlude()
            .left(origin.x)
            .top(origin.y)
            .w(size.width)
            .h(size.height)
            .flex()
            .flex_col()
            .overflow_hidden()
            .rounded(t.radius)
            .border_1()
            .border_color(t.border)
            .bg(t.background)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| this.raise(id, cx)),
            )
            .child(title)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .child(hosted.view.clone()),
            )
            .when(!phone, |window| window.child(grip))
    }
}
