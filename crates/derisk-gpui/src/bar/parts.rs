//! The small widgets the bar is made of.

use gpui::{
    Div, ElementId, InteractiveElement as _, ParentElement, Rgba, SharedString, Stateful, Styled,
    div, px,
};
use mcsapi_components_gpui::{
    Tokens,
    ui::{Icon, IconName, IconSize},
};

/// How tall the bar is: what the session reserves for it.
pub const HEIGHT: f32 = 32.0;

/// The widgets of a bar drawn with `tokens`.
#[derive(Clone, Copy)]
pub struct Parts {
    /// The theme's colours.
    pub tokens: Tokens,
}

impl Parts {
    /// A flat button showing `icon`; its caller adds the click.
    pub fn tool(&self, id: impl Into<ElementId>, icon: IconName) -> Stateful<Div> {
        let hover = self.tokens.hover;
        div()
            .id(id)
            .flex_none()
            .size(px(26.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(self.tokens.radius)
            .cursor_pointer()
            .hover(move |style| style.bg(hover))
            .child(Icon::new(icon).size(IconSize::Small))
    }

    /// A flat button holding anything, such as a tray icon.
    pub fn slot(&self, id: impl Into<ElementId>) -> Stateful<Div> {
        let hover = self.tokens.hover;
        div()
            .id(id)
            .flex_none()
            .size(px(26.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(self.tokens.radius)
            .cursor_pointer()
            .hover(move |style| style.bg(hover))
    }

    /// A machine's name on a pill in its label's colour, white or black
    /// text whichever reads better on it.
    pub fn pill(name: impl Into<SharedString>, rgb: [u8; 3]) -> Div {
        let [r, g, b] = rgb;
        let fill = Rgba {
            r: f32::from(r) / 255.0,
            g: f32::from(g) / 255.0,
            b: f32::from(b) / 255.0,
            a: 1.0,
        };
        let luma = 0.299 * fill.r + 0.587 * fill.g + 0.114 * fill.b;
        let ink = if luma > 0.55 { 0.0 } else { 1.0 };
        div()
            .flex_none()
            .px(px(8.0))
            .h(px(18.0))
            .flex()
            .items_center()
            .rounded(px(9.0))
            .bg(fill)
            .text_size(px(12.0))
            .text_color(Rgba {
                r: ink,
                g: ink,
                b: ink,
                a: 1.0,
            })
            .child(name.into())
    }

    /// A dot in a machine's label colour, ringed so it shows on any bar.
    pub fn dot(&self, id: impl Into<ElementId>, rgb: [u8; 3]) -> Stateful<Div> {
        let [r, g, b] = rgb;
        let fill = Rgba {
            r: f32::from(r) / 255.0,
            g: f32::from(g) / 255.0,
            b: f32::from(b) / 255.0,
            a: 1.0,
        };
        self.slot(id).child(
            div()
                .size(px(10.0))
                .rounded_full()
                .bg(fill)
                .border_1()
                .border_color(self.tokens.muted_foreground),
        )
    }
}
