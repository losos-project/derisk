//! What the cards are made of.

use gpui::{
    App, ClickEvent, Context, Div, FontWeight, Hsla, InteractiveElement as _, ParentElement, Role,
    SharedString, Stateful, StatefulInteractiveElement as _, Styled, div, px, relative,
};
use mcsapi_components_gpui::Measure;

use super::{GuideView, Keys, PADDING, Press};
use crate::bar::look::Look;
use derisk_gpui_kit::{frame::Frame, login::LoginLook, say::Named};

/// Namespace of what both windows draw alike.
pub(super) struct Parts;

impl Parts {
    /// Between any two things.
    pub(super) const GAP: f32 = 3.0;

    /// The window's root, with the card's fill.
    pub(super) fn root(look: &Look, cx: &App) -> Div {
        Frame::root(cx)
            .bg(look.fill)
            .p(px(PADDING))
            .text_size(Measure::text(13.0))
            .font_weight(FontWeight::NORMAL)
            .line_height(relative(LoginLook::LEADING))
            .text_color(look.ink)
    }

    /// One shortcut: its keys in a column of `width`, then what they do.
    pub(super) fn row(keys: &Keys, width: f32, look: &Look, cx: &App) -> Stateful<Div> {
        let (monospace, _) = Frame::monospace(cx);
        let id = format!("{} {}", keys.label, keys.keys);
        div()
            .id(SharedString::from(id))
            .named(Role::ListItem, keys.label)
            .aria_keyshortcuts(keys.keys.clone())
            .aria_description(keys.keys.clone())
            .flex_none()
            .h(px(18.0))
            .flex()
            .items_center()
            .gap(Measure::space(8.0))
            .child(
                div()
                    .flex_none()
                    .w(px(width))
                    .font_family(monospace)
                    .text_color(look.accent)
                    .child(keys.keys.clone()),
            )
            .child(keys.label)
    }
}

impl GuideView {
    /// A button that presses `press`.
    pub(super) fn button(
        label: &'static str,
        press: Press,
        look: &Look,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let hover = look.hover;
        Self::filled(label, press, look.menu, cx)
            .text_color(look.button)
            .hover(move |button| button.bg(hover))
    }

    /// The same, filled with `fill`.
    pub(super) fn filled(
        label: &'static str,
        press: Press,
        fill: Hsla,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        Look::press(label, fill)
            .on_click(cx.listener(move |this, _: &ClickEvent, _, _| this.press(press)))
    }
}
