//! A tool: a button that is only its icon, with its name under the pointer.

use gpui::{
    AnyElement, App, ClickEvent, ParentElement, Role, Stateful, StatefulInteractiveElement as _,
    Styled, Window, div, prelude::*,
};
use mcsapi_components_gpui::{ButtonSize, Measure, Tokens, tooltip};

use super::Frame;
use crate::say::Named as _;

impl Frame {
    /// The tool `name`, drawn as `icon`. It is dimmed and takes no clicks
    /// unless `enabled`.
    #[must_use]
    pub fn tool(
        cx: &App,
        name: &'static str,
        icon: AnyElement,
        enabled: bool,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Stateful<gpui::Div> {
        let t = Tokens::get(cx);
        let (hover, ring) = (t.hover, t.ring);
        let button = div()
            .id(name)
            .named(Role::Button, name)
            .flex()
            .items_center()
            .justify_center()
            .size(Measure::control(ButtonSize::Icon.height()))
            .rounded(t.radius)
            .border_1()
            .border_color(gpui::transparent_black())
            .child(icon);
        let button = if enabled {
            button
                .focusable()
                .cursor_pointer()
                .focus(move |style| style.border_color(ring))
                .hover(move |style| style.bg(hover))
                .on_click(on_click)
        } else {
            button.opacity(0.5)
        };
        tooltip(format!("{name}-tip"), name, button)
    }
}
