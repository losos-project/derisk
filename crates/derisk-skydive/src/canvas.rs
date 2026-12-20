//! Transparent click-through GPUI annotation canvas.

use gpui::{AnyElement, Div, IntoElement, ParentElement, Styled, div, px, rgba};

use crate::{OverlayPrimitive, Rgba, SkydiveUiState};

/// Converts an 8-bit [`Rgba`] to GPUI's packed `0xRRGGBBAA` colour.
use crate::shapes::{label_chip, render_arrow, render_spotlight, render_text_card};
pub(crate) fn gpui_rgba(c: Rgba) -> gpui::Rgba {
    let packed =
        (u32::from(c.r) << 24) | (u32::from(c.g) << 16) | (u32::from(c.b) << 8) | u32::from(c.a);
    rgba(packed)
}

/// Renders the active screen-edge indicator and all overlay annotations.
pub(crate) fn render(state: &SkydiveUiState) -> Div {
    let (out_w, out_h) = (state.output_size.0 as f32, state.output_size.1 as f32);
    let mut layer = div().absolute().inset_0().size_full();

    if state.active {
        // Inset by 2 px so pixel (0, 0) preserves the transparent backdrop key.
        layer = layer.child(
            div()
                .absolute()
                .top(px(2.0))
                .left(px(2.0))
                .w(px((out_w - 4.0).max(1.0)))
                .h(px((out_h - 4.0).max(1.0)))
                .border_2()
                .border_color(gpui_rgba(Rgba::accent()))
                .rounded(px(6.0)),
        );
    }

    for primitive in &state.primitives {
        layer = layer.child(render_primitive(primitive, out_w, out_h));
    }
    layer
}

fn render_primitive(primitive: &OverlayPrimitive, out_w: f32, out_h: f32) -> AnyElement {
    match primitive {
        OverlayPrimitive::Circle {
            x,
            y,
            radius,
            color,
            label,
        } => render_circle(
            *x,
            *y,
            *radius,
            color.unwrap_or_else(Rgba::accent),
            label.as_deref(),
        ),
        OverlayPrimitive::RectHighlight {
            x,
            y,
            width,
            height,
            color,
            label,
        } => render_rect(
            *x,
            *y,
            *width,
            *height,
            color.unwrap_or_else(Rgba::accent),
            label.as_deref(),
        ),
        OverlayPrimitive::Arrow {
            from_x,
            from_y,
            to_x,
            to_y,
            color,
            label,
        } => render_arrow(
            *from_x,
            *from_y,
            *to_x,
            *to_y,
            color.unwrap_or_else(Rgba::accent),
            label.as_deref(),
        ),
        OverlayPrimitive::Spotlight {
            x,
            y,
            width,
            height,
            dim_alpha,
        } => render_spotlight(
            *x,
            *y,
            *width,
            *height,
            dim_alpha.unwrap_or(140),
            out_w,
            out_h,
        ),
        OverlayPrimitive::TextCard {
            x,
            y,
            text,
            bg,
            fg,
            max_width,
        } => render_text_card(
            *x,
            *y,
            text,
            bg.unwrap_or_else(Rgba::surface),
            fg.unwrap_or_else(Rgba::text),
            max_width.unwrap_or(320.0),
        ),
    }
}

fn render_circle(x: f32, y: f32, radius: f32, color: Rgba, label: Option<&str>) -> AnyElement {
    let d = radius * 2.0;
    let mut node = div()
        .absolute()
        .left(px((x - radius).max(2.0)))
        .top(px((y - radius).max(2.0)))
        .w(px(d))
        .h(px(d))
        .rounded_full()
        .border_2()
        .border_color(gpui_rgba(color));
    if let Some(text) = label.filter(|s| !s.is_empty()) {
        node = node.child(label_chip(text, color));
    }
    node.into_any_element()
}

fn render_rect(
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    color: Rgba,
    label: Option<&str>,
) -> AnyElement {
    let fill = Rgba::new(color.r, color.g, color.b, 36);
    let mut node = div()
        .absolute()
        .left(px(x.max(2.0)))
        .top(px(y.max(2.0)))
        .w(px(width))
        .h(px(height))
        .rounded(px(6.0))
        .bg(gpui_rgba(fill))
        .border_2()
        .border_color(gpui_rgba(color));
    if let Some(text) = label.filter(|s| !s.is_empty()) {
        node = node.child(label_chip(text, color));
    }
    node.into_any_element()
}
