//! Learning where the field is drawn, for the dot that lands on it.

use std::{cell::Cell, rc::Rc};

use gpui::{Bounds, Pixels, Styled, canvas};

/// Where something was drawn on the last frame.
#[derive(Clone, Debug, Default)]
pub struct Probe(Rc<Cell<Option<Bounds<Pixels>>>>);

impl Probe {
    /// Where it was drawn, if it has been.
    #[must_use]
    pub fn bounds(&self) -> Option<Bounds<Pixels>> {
        self.0.get()
    }

    /// An empty element that takes the bounds of its parent, which must
    /// position its children (`relative`).
    #[must_use]
    pub fn element(&self) -> impl gpui::IntoElement {
        let seen = self.0.clone();
        canvas(move |bounds, _, _| seen.set(Some(bounds)), |_, (), _, _| {})
            .absolute()
            .size_full()
    }
}
