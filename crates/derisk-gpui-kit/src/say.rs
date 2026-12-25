//! What a screen reader, and the agent's element search, is told of what is
//! drawn: GPUI tells them only of elements with a role.

use gpui::{
    Element, ElementId, InteractiveElement, ParentElement, Role, SharedString, Stateful,
    StatefulInteractiveElement,
};

/// Something that is more than its text.
pub trait Named: StatefulInteractiveElement {
    /// Says that this is a `role` called `name`.
    #[must_use]
    fn named(self, role: Role, name: impl Into<SharedString>) -> Self {
        self.role(role).aria_label(name)
    }
}

impl<E: StatefulInteractiveElement> Named for E {}

/// Somewhere for text.
pub trait Reads: InteractiveElement + ParentElement + Element {
    /// Shows `text`, which is read out as it is; nothing is when it is
    /// empty. `id` tells it from what is beside it.
    #[must_use]
    fn reads(self, id: impl Into<ElementId>, text: impl Into<SharedString>) -> Stateful<Self> {
        let text = text.into();
        let line = self.child(text.clone()).id(id);
        if text.is_empty() {
            return line;
        }
        line.role(Role::Label).aria_value(text)
    }
}

impl<E: InteractiveElement + ParentElement + Element> Reads for E {}
