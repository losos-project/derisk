//! Entries that hold others, which the sidebar shows under them once a press
//! unfolds them.

use gpui::{App, Div, ElementId, Role, Stateful, div, prelude::*, px};
use mcsapi_components_gpui::{Measure, Tokens};

use super::Sidebar;
use crate::{frame::Frame, glyph::Glyphs, say::Named as _};

impl Sidebar {
    /// The entry `name` that holds others, `unfolded` or not, with an arrow
    /// that says so. It is `open` while the open page is one that it hides.
    /// In a narrow window a click leaves the sidebar open, for those under it.
    #[must_use]
    pub fn accordion(
        &self,
        cx: &App,
        glyphs: &Glyphs,
        icon: &str,
        name: &str,
        unfolded: bool,
        open: bool,
    ) -> Stateful<Div> {
        if open {
            self.at(name.to_owned());
        }
        let tokens = Tokens::get(cx);
        let arrow = if unfolded { "pan-down" } else { "pan-end" };
        Self::by_keys(cx, Frame::nav_item(cx, name.to_owned(), open))
            .named(Role::Button, name.to_owned())
            .aria_expanded(unfolded)
            .child(glyphs.entry(icon, cx))
            .child(div().flex_1().min_w_0().child(name.to_owned()))
            .child(glyphs.show(arrow, 16.0, tokens.foreground))
    }

    /// An entry under [`Self::accordion`], with `count` at the edge: its
    /// `label` stands under the name of the one that holds it. The bar of a
    /// narrow window calls its page `name`.
    #[must_use]
    pub fn part(
        &self,
        cx: &App,
        id: impl Into<ElementId>,
        name: &str,
        label: &str,
        count: usize,
        open: bool,
    ) -> Stateful<Div> {
        let icon = px(16.0);
        Self::by_keys(cx, self.item(cx, id, name, open))
            .named(Role::Button, label.to_owned())
            .pl(Measure::space(10.0) + icon + Measure::space(8.0))
            .child(div().flex_1().min_w_0().child(label.to_owned()))
            .child(div().flex_none().child(count.to_string()))
    }

    /// Lets Tab reach `entry`, which Enter and Space then press.
    fn by_keys(cx: &App, entry: Stateful<Div>) -> Stateful<Div> {
        let hover = Tokens::get(cx).hover;
        entry
            .tab_index(0)
            .focus_visible(move |style| style.bg(hover))
    }
}
