//! The small widgets the bar is made of.

use gpui::{
    Div, ElementId, InteractiveElement as _, ParentElement, Rgba, Role, SharedString, Stateful,
    Styled, div, px,
};
use mcsapi_components_gpui::Measure;

use super::look::Look;
use derisk_gpui_kit::say::Named;

/// How tall a desktop's bar is: what the session reserves for it unless it
/// is a tablet's. The compositor sizes the window, whatever this says.
pub const HEIGHT: f32 = 28.0;

/// A machine's label colour as GPUI's.
fn label(rgb: [u8; 3]) -> Rgba {
    let [r, g, b] = rgb;
    Rgba {
        r: f32::from(r) / 255.0,
        g: f32::from(g) / 255.0,
        b: f32::from(b) / 255.0,
        a: 1.0,
    }
}

/// A button called `name` with no frame: its caller adds what it holds and
/// its click.
pub fn flat(id: impl Into<ElementId>, name: impl Into<SharedString>, look: &Look) -> Stateful<Div> {
    let focused = look.hover;
    div()
        .id(id)
        .named(Role::Button, name)
        .tab_index(0)
        .rounded(px(2.0))
        .focus_visible(move |style| style.bg(focused))
        .flex_none()
        .flex()
        .items_center()
        .cursor_pointer()
}

/// A machine's name on a pill in its label's colour, white or black
/// text whichever reads better on it.
pub fn pill(name: impl Into<SharedString>, rgb: [u8; 3]) -> Div {
    let fill = label(rgb);
    let luma = 0.2126 * fill.r + 0.7152 * fill.g + 0.0722 * fill.b;
    let ink = if luma > 140.0 / 255.0 { 0.0 } else { 1.0 };
    div()
        .flex_none()
        .px(Measure::space(8.0))
        .py(px(2.0))
        .flex()
        .items_center()
        .rounded_full()
        .bg(fill)
        .text_size(Measure::text(13.0))
        .text_color(Rgba {
            r: ink,
            g: ink,
            b: ink,
            a: 1.0,
        })
        .child(name.into())
}

/// A dot in a machine's label colour, ringed so it shows on any bar:
/// `filled` for one that runs, an open ring for one on its way.
pub fn dot(
    id: impl Into<ElementId>,
    name: impl Into<SharedString>,
    rgb: [u8; 3],
    filled: bool,
    look: &Look,
) -> Stateful<Div> {
    let mut ring = look.ink;
    ring.a *= 0.5;
    let circle = div().size(px(11.0)).rounded_full();
    let circle = if filled {
        circle.bg(label(rgb)).border_1().border_color(ring)
    } else {
        circle.border_2().border_color(label(rgb))
    };
    flat(id, name, look)
        .w(px(12.0))
        .h(px(18.0))
        .justify_center()
        .child(circle)
}
