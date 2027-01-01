//! Text that a screen reader reads as it is drawn.

use gpui::{
    Div, InteractiveElement as _, Role, SharedString, Stateful, StatefulInteractiveElement as _,
};
use mcsapi_components_gpui::{Tokens, typography};

/// A line of a dialog.
pub(crate) struct Told;

impl Told {
    /// The dialog's heading.
    pub(crate) fn title(tokens: &Tokens, text: &str) -> Stateful<Div> {
        Self::line("title", text, |text| typography::large(tokens, text))
    }

    /// Anything else, told from what is beside it by `id`.
    pub(crate) fn text(tokens: &Tokens, id: &'static str, text: &str) -> Stateful<Div> {
        Self::line(id, text, |text| typography::p(tokens, text))
    }

    fn line(id: &'static str, text: &str, draw: impl FnOnce(SharedString) -> Div) -> Stateful<Div> {
        let text = SharedString::from(text.to_owned());
        draw(text.clone()).id(id).role(Role::Label).aria_value(text)
    }
}
