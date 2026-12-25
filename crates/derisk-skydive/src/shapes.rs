//! Composite annotation shapes (arrows, dimmed spotlights, text cards).

use crate::primitives::Rgba;
use gpui::{AnyElement, Div, IntoElement, ParentElement, Styled, div, px, rgba};

pub(crate) fn render_arrow(
    from_x: f32,
    from_y: f32,
    to_x: f32,
    to_y: f32,
    color: Rgba,
    label: Option<&str>,
) -> AnyElement {
    let mut group = div().absolute().inset_0();
    let steps = 8_u8;
    for i in 0..=steps {
        let t = f32::from(i) / f32::from(steps);
        let px_x = from_x + (to_x - from_x) * t;
        let px_y = from_y + (to_y - from_y) * t;
        let dot = if i == steps { 12.0 } else { 5.0 };
        group = group.child(
            div()
                .absolute()
                .left(px((px_x - dot / 2.0).max(2.0)))
                .top(px((px_y - dot / 2.0).max(2.0)))
                .w(px(dot))
                .h(px(dot))
                .rounded_full()
                .bg(gpui_rgba(color)),
        );
    }
    if let Some(text) = label.filter(|s| !s.is_empty()) {
        group = group.child(
            div()
                .absolute()
                .left(px(from_x.max(2.0)))
                .top(px((from_y - 22.0).max(4.0)))
                .child(label_chip(text, color)),
        );
    }
    group.into_any_element()
}

pub(crate) fn render_spotlight(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    dim_alpha: u8,
    out_w: f32,
    out_h: f32,
) -> AnyElement {
    let shade = gpui_rgba(Rgba::new(8, 12, 22, dim_alpha));
    let right_x = (x + w).min(out_w);
    let bottom_y = (y + h).min(out_h);
    div()
        .absolute()
        .inset_0()
        .child(
            div()
                .absolute()
                .left(px(2.0))
                .top(px(2.0))
                .w(px((out_w - 4.0).max(0.0)))
                .h(px((y - 2.0).max(0.0)))
                .bg(shade),
        )
        .child(
            div()
                .absolute()
                .left(px(2.0))
                .top(px(bottom_y))
                .w(px((out_w - 4.0).max(0.0)))
                .h(px((out_h - bottom_y - 2.0).max(0.0)))
                .bg(shade),
        )
        .child(
            div()
                .absolute()
                .left(px(2.0))
                .top(px(y))
                .w(px((x - 2.0).max(0.0)))
                .h(px(h))
                .bg(shade),
        )
        .child(
            div()
                .absolute()
                .left(px(right_x))
                .top(px(y))
                .w(px((out_w - right_x - 2.0).max(0.0)))
                .h(px(h))
                .bg(shade),
        )
        .into_any_element()
}

pub(crate) fn render_text_card(
    x: f32,
    y: f32,
    text: &str,
    bg: Rgba,
    fg: Rgba,
    max_width: f32,
) -> AnyElement {
    div()
        .absolute()
        .left(px(x.max(4.0)))
        .top(px(y.max(4.0)))
        .max_w(px(max_width))
        .px(px(12.0))
        .py(px(8.0))
        .rounded(px(8.0))
        .bg(gpui_rgba(bg))
        .border_1()
        .border_color(gpui_rgba(Rgba::accent()))
        .text_color(gpui_rgba(fg))
        .text_size(px(13.0))
        .child(text.to_owned())
        .into_any_element()
}

/// A label over a frame `height` tall whose top is at `y`, or under one that
/// has no room above it, so that it hides nothing of what it names.
pub(crate) fn label_beside(text: &str, color: Rgba, y: f32, height: f32) -> Div {
    let top = if y < 28.0 { height + 2.0 } else { -26.0 };
    label_chip(text, color)
        .absolute()
        .left(px(-2.0))
        .top(px(top))
}

fn label_chip(text: &str, color: Rgba) -> Div {
    div()
        .whitespace_nowrap()
        .px(px(6.0))
        .py(px(2.0))
        .rounded(px(4.0))
        .bg(gpui_rgba(Rgba::new(color.r, color.g, color.b, 230)))
        .text_color(gpui_rgba(Rgba::text()))
        .text_size(px(11.0))
        .child(text.to_owned())
}

fn gpui_rgba(c: Rgba) -> gpui::Rgba {
    rgba(c.to_u32())
}
