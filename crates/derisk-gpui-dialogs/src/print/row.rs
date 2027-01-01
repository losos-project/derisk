//! A line of the dialog: a thing to set, and what sets it.

use gpui::{Context, Div, IntoElement, ParentElement as _, SharedString, Styled as _, div};
use mcsapi_components_gpui::{Measure, Select};

use super::Print;

impl Print {
    /// How wide what sets a thing is, in pixels.
    pub(super) const fn control() -> f32 {
        260.0
    }

    /// A thing to set, and what sets it.
    pub(super) fn row(label: impl Into<SharedString>, control: impl IntoElement) -> Div {
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(Measure::space(12.0))
            .text_size(Measure::text(14.0))
            .child(label.into())
            .child(control)
    }

    /// A list of `names` to choose one from, which `set` does.
    pub(super) fn list(
        id: impl Into<SharedString>,
        label: &str,
        names: Vec<String>,
        chosen: Option<usize>,
        cx: &mut Context<Self>,
        set: impl Fn(&mut Self, usize, &mut Context<Self>) + 'static,
    ) -> Div {
        let select = Select::new(id.into(), names, chosen)
            .label(label.to_owned())
            .width(Self::control())
            .on_change(cx.listener(move |this, chosen: &Option<usize>, _, cx| {
                if let Some(chosen) = *chosen {
                    set(this, chosen, cx);
                }
                cx.notify();
            }));
        Self::row(label.to_owned(), select)
    }
}
