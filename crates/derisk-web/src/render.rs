//! Drawing the desktop: the top bar over the area the windows sit in.

use derisk_gpui_kit::theme::DesktopTheme;
use gpui::{
    Context, InteractiveElement as _, IntoElement, MouseButton, MouseMoveEvent, ParentElement as _,
    Render, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use mcsapi_components_gpui::Tokens;

use crate::Desktop;

impl Desktop {
    /// Narrower than this, windows fill the page, as on a phone.
    const PHONE: f32 = 600.0;
}

impl Render for Desktop {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Tokens::get(cx);
        let fonts = cx
            .try_global::<DesktopTheme>()
            .map(|theme| theme.0.fonts.clone())
            .unwrap_or_default();
        let viewport = window.viewport_size();
        let phone = viewport.width < px(Self::PHONE);
        let mut area = viewport;
        area.height -= Self::BAR;
        let windows: Vec<_> = self
            .windows
            .iter()
            .map(|hosted| Self::chrome(hosted, phone, area, cx).into_any_element())
            .collect();
        let empty = windows.is_empty();
        div()
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .bg(t.background)
            .text_color(t.foreground)
            .font_family(fonts.sans.clone())
            .text_size(px(fonts.size))
            .child(self.top_bar(phone, cx))
            .child(
                div()
                    .flex_1()
                    .relative()
                    .overflow_hidden()
                    .when(empty, |stage| {
                        stage.child(
                            div()
                                .size_full()
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_color(t.muted_foreground)
                                .child("Open an app from the bar above."),
                        )
                    })
                    .children(windows),
            )
            // While a window is held, a sheet over everything hears the
            // pointer, whatever window it passes over.
            .when(self.drag.is_some(), |desktop| {
                desktop.child(
                    div()
                        .absolute()
                        .inset_0()
                        .occlude()
                        .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                            this.drag_to(event.position, cx);
                        }))
                        .on_mouse_up(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                this.drag = None;
                                cx.notify();
                            }),
                        ),
                )
            })
    }
}
