//! The one box over a page, for a path to go to and for what to look for.

use gpui::{
    App, Entity, Focusable as _, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div,
};
use mcsapi_components_gpui::{Input, TextInput};

/// Namespace of the box: how it is drawn, and how it takes the keyboard.
#[derive(Clone, Copy, Debug)]
pub struct AddressBox;

impl AddressBox {
    /// The box. A click into it selects what it holds, so that typing
    /// replaces it; the next click puts the cursor in it as usual.
    pub fn show(
        input: &Entity<TextInput>,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let entered = window.use_keyed_state("address-entered", cx, |_, _| false);
        let (down, field) = (entered.clone(), input.clone());
        div()
            .id("address")
            .flex_none()
            .child(Input::new(input))
            .capture_any_mouse_down(move |_, window, cx| {
                let is_new = !field.focus_handle(cx).is_focused(window);
                down.update(cx, |entered, _| *entered = is_new);
            })
            .on_click(move |_, window, cx| {
                if entered.update(cx, |entered, _| std::mem::take(entered)) {
                    Self::select_all(window, cx);
                }
            })
    }

    /// Gives the box the keyboard, with what it holds selected.
    pub fn enter(input: &Entity<TextInput>, window: &mut Window, cx: &mut App) {
        input.update(cx, |input, cx| input.focus(window, cx));
        Self::select_all(window, cx);
    }

    fn select_all(window: &mut Window, cx: &mut App) {
        if let Ok(all) = cx.build_action("mcsapi_text_input::SelectAll", None) {
            window.dispatch_action(all, cx);
        }
    }
}
