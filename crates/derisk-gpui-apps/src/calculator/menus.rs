//! The Calculator's menu, and what it does.

use derisk_gpui_kit::menus::Menus;
use gpui::{App, Context, Div, Menu, MenuItem, actions, prelude::*};
use mcsapi_components_gpui::MenuBar;

use super::Calculator;

actions!(
    calculator,
    [
        /// Empties the expression, as the C key does.
        Clear,
        /// Forgets what was calculated.
        ClearHistory,
    ]
);

impl Calculator {
    pub(super) fn menus(&self, cx: &App) -> MenuBar {
        let clear = [
            MenuItem::separator(),
            MenuItem::action("Clear", Clear).disabled(self.app.input.is_empty()),
            MenuItem::action("Clear history", ClearHistory).disabled(self.app.history.is_empty()),
        ];
        let edit = Menus::text_items(cx).into_iter().chain(clear);
        MenuBar::new([Menu::new("Edit").items(edit)])
    }

    /// Has `root` do what the menu says.
    pub(super) fn with_actions(root: Div, cx: &mut Context<Self>) -> Div {
        root.on_action(cx.listener(|this, _: &Clear, _, cx| this.press("C", cx)))
            .on_action(cx.listener(|this, _: &ClearHistory, _, cx| this.clear_history(cx)))
    }
}
