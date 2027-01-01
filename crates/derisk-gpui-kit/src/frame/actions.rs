//! What can be done with something, folded under it.

use gpui::{Div, ElementId, FontWeight, IntoElement, ParentElement, SharedString, Styled};
use mcsapi_components_gpui::{Collapsible, Measure};

use super::Frame;

impl Frame {
    /// The line `says`, which opens to the `actions` there are for it. A
    /// page shows only its main step at once; the rest waits in one of these.
    pub fn actions<A: IntoElement>(
        id: impl Into<ElementId>,
        says: impl Into<SharedString>,
        actions: impl IntoIterator<Item = A>,
    ) -> Collapsible {
        let says = says.into();
        // Never cut: it may be a sentence.
        let line = gpui::div()
            .py(Measure::space(6.0))
            .font_weight(FontWeight::MEDIUM)
            .child(says.clone());
        Collapsible::new(id, says)
            .header(line)
            .child(Self::side_by_side(actions))
    }

    /// Buttons beside each other, in as many lines as they need.
    pub fn side_by_side<A: IntoElement>(actions: impl IntoIterator<Item = A>) -> Div {
        gpui::div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(Measure::space(8.0))
            .children(actions)
    }
}
