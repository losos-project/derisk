//! The cards' text fields.

use derisk_nearest::Nearest;
use gpui::{
    AppContext as _, ClickEvent, Context, Div, Entity, Focusable as _, InteractiveElement as _,
    ParentElement, Stateful, StatefulInteractiveElement as _, Styled, div,
    prelude::FluentBuilder as _, px,
};
use mcsapi_components_gpui::{Measure, TextInput};

use super::WidgetsView;
use crate::bar::look::Look;

impl WidgetsView {
    /// A field in the card's own colour, framed once it is of use.
    pub(super) fn typed(
        &mut self,
        key: &str,
        hint: &str,
        lines: usize,
        look: &Look,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let field = self.field(key, hint, cx);
        let focused = self.typed.as_deref() == Some(key);
        let (accent, ink, line) = (look.accent, look.ink, look.quiet);
        let focus = field.clone();
        let rows: f32 = lines.nearest();
        div()
            .id(key.to_owned())
            .relative()
            .min_h(px(16.0 * rows + 4.0))
            .px(Measure::space(3.0))
            .py(px(1.0))
            .rounded(px(2.0))
            .border_1()
            .border_color(look.fill)
            .when(focused, |field| {
                field.border_color(ink).child(
                    div()
                        .absolute()
                        .top(px(-5.0))
                        .bottom(px(-5.0))
                        .left(px(-5.0))
                        .right(px(-5.0))
                        .rounded(px(5.0))
                        .border_2()
                        .border_color(accent),
                )
            })
            .when(!focused, |field| {
                field.hover(move |field| field.border_color(line))
            })
            .on_click(cx.listener(move |_, _: &ClickEvent, window, cx| {
                focus.update(cx, |field, cx| {
                    if !field.focus_handle(cx).is_focused(window) {
                        field.focus(window, cx);
                    }
                });
            }))
            .child(field)
    }

    /// The field `key`, empty the first time.
    fn field(&mut self, key: &str, hint: &str, cx: &mut Context<Self>) -> Entity<TextInput> {
        let new = || {
            cx.new(|cx| {
                TextInput::new(cx)
                    .text_size(Self::TEXT)
                    .multiline(true)
                    .placeholder(hint.to_owned())
                    .label(hint.to_owned())
            })
        };
        let field = self.fields.entry(key.to_owned());
        field.or_insert_with(new).clone()
    }
}
