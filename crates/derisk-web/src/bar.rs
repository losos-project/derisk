//! The top bar: the apps to open and the clock.

use derisk_gpui::Program;
use gpui::{
    Context, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, div, prelude::FluentBuilder as _, px,
};
use mcsapi_components_gpui::Tokens;

use crate::Desktop;

impl Desktop {
    pub(crate) fn top_bar(&self, phone: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Tokens::get(cx);
        let buttons = Program::all()
            .into_iter()
            .filter(|program| program.in_browser())
            .map(|program| {
                div()
                    .id(program.id())
                    .px(px(10.0))
                    .py(px(5.0))
                    .rounded(t.radius)
                    .cursor_pointer()
                    .hover(move |style| style.bg(t.hover))
                    .child(program.title())
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.launch(program, None, window, cx);
                    }))
            });
        div()
            .flex_none()
            .h(Self::BAR)
            .flex()
            .items_center()
            .gap(px(4.0))
            .px(px(12.0))
            .bg(t.card)
            .border_b_1()
            .border_color(t.border)
            .when(!phone, |bar| bar.child(div().pr(px(8.0)).child("derisk")))
            .children(buttons)
            .when(!phone, |bar| {
                bar.child(div().flex_1()).child(
                    div()
                        .text_color(t.muted_foreground)
                        .text_size(px(13.0))
                        .child(self.clock.clone()),
                )
            })
    }
}
