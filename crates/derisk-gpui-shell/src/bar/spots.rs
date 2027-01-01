//! Where the bar's buttons are, so a menu can open under the one that
//! asked for it and not under the pointer.

use std::{cell::Cell, cell::RefCell, collections::HashMap, rc::Rc};

use gpui::{AnyElement, Bounds, IntoElement, Pixels, Styled, Window, canvas};

/// The place of the title, which is not one of the menus.
pub const TITLE: usize = usize::MAX;

/// The place of the clock.
pub const CLOCK: usize = TITLE - 1;

/// The bounds each tracked element was last drawn at, by key.
#[derive(Default)]
pub struct Spots(RefCell<HashMap<usize, Rc<Cell<Bounds<Pixels>>>>>);

impl Spots {
    /// The place of the indicator at `index`, counted down from the title.
    pub const fn chip(index: usize) -> usize {
        TITLE - 1 - index
    }

    fn cell(&self, key: usize) -> Rc<Cell<Bounds<Pixels>>> {
        Rc::clone(self.0.borrow_mut().entry(key).or_default())
    }

    /// An element to put inside the one to track, filling it.
    pub fn track(&self, key: usize) -> AnyElement {
        let cell = self.cell(key);
        canvas(move |at, _: &mut Window, _| cell.set(at), |_, (), _, _| ())
            .absolute()
            .size_full()
            .into_any_element()
    }

    /// Where the element tracked as `key` was drawn.
    pub fn bounds(&self, key: usize) -> Bounds<Pixels> {
        self.cell(key).get()
    }
}
