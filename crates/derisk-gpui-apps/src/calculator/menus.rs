//! The Calculator's menu, and what it does.

use derisk_gpui_kit::{RightClick, RightClicked, menus::Menus};
use derisk_words::t;
use gpui::{App, Context, Div, actions, prelude::*};
use mcsapi_components_gpui::{Menu, MenuBar, MenuItem};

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
        MenuBar::new([Menu::new(t!("Edit")).items(self.items(cx))])
    }

    /// What can be done now, from the menu and a right click.
    pub(super) fn items(&self, cx: &App) -> Vec<MenuItem> {
        let clear = [
            MenuItem::separator(),
            MenuItem::action(t!("Clear"), Clear).disabled(self.app.input.is_empty()),
            MenuItem::action(t!("Clear history"), ClearHistory)
                .disabled(self.app.history.is_empty()),
        ];
        Menus::text_items(cx).into_iter().chain(clear).collect()
    }

    /// Has `root` do what the menu says.
    pub(super) fn with_actions(root: Div, cx: &mut Context<Self>) -> Div {
        root.on_action(cx.listener(|this, _: &Clear, _, cx| this.press("C", cx)))
            .on_action(cx.listener(|this, _: &ClearHistory, _, cx| this.clear_history(cx)))
    }
}

impl RightClicked for Calculator {
    fn right_click(&mut self) -> &mut RightClick {
        &mut self.right_click
    }

    fn right_click_items(&mut self, cx: &App) -> Vec<MenuItem> {
        self.items(cx)
    }
}
