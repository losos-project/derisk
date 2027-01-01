//! The Privacy page's lists that can be added to and removed from.

use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant, Input, Measure};

use crate::{SettingsWindow, field::Field};

impl SettingsWindow {
    /// A line of `text` with a Remove button that runs `remove`.
    pub(super) fn removable(
        cx: &mut Context<Self>,
        id: (&'static str, usize),
        text: String,
        remove: impl Fn(&mut Self) + 'static,
    ) -> AnyElement {
        div()
            .max_w_full()
            .flex()
            .items_center()
            .gap(Measure::space(8.0))
            .child(div().min_w_0().child(text))
            .child(
                Button::new(t!("Remove"))
                    .id(id)
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        remove(this);
                        cx.notify();
                    })),
            )
            .into_any_element()
    }

    /// A field with an Add button: `add` is given the typed text and says
    /// whether it was taken, which empties the field.
    pub(super) fn adder(
        &mut self,
        cx: &mut Context<Self>,
        field: Field,
        id: &'static str,
        add: fn(String, &mut Self) -> bool,
    ) -> AnyElement {
        // The button and the gap beside the field.
        const ADD: f32 = 62.0;
        let input = self.field(field, cx);
        let width = if self.phone { 180.0 } else { 260.0 };
        div()
            .flex()
            .items_center()
            .gap(Measure::space(8.0))
            .child(Input::new(&input).width(self.room.fit(width + ADD) - ADD))
            .child(
                Button::new(t!("Add"))
                    .id(id)
                    .size(ButtonSize::Sm)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let text = this.typed(field, cx).trim().to_owned();
                        if add(text, this) {
                            this.type_into(field, String::new(), cx);
                        }
                        cx.notify();
                    })),
            )
            .into_any_element()
    }
}
