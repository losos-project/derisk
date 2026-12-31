//! The System Monitor's menus, the key that does the same, and what they do.

use derisk_gpui_kit::{frame::Frame, menus::Menus};
use derisk_monitor::View;
use gpui::{Action, App, Context, Div, KeyBinding, Menu, MenuItem, actions, prelude::*};
use mcsapi_components_gpui::MenuBar;

use super::{Monitor, columns::Column};

actions!(
    monitor,
    [
        /// Asks whether to end the selected process.
        EndProcess,
    ]
);

/// Orders the processes by a column.
#[derive(Clone, Debug, PartialEq, Action)]
#[action(namespace = monitor, no_json)]
struct SortBy(derisk_monitor::SortKey);

impl Monitor {
    pub(super) fn bind_keys(cx: &mut App) {
        let end = KeyBinding::new("delete", EndProcess, Some("Monitor"));
        Menus::bind_keys(cx, [end]);
    }

    /// Whether the selected process is one the person may end.
    fn can_end(&self) -> bool {
        let selected = self.app.selected_process();
        self.app.view == View::Processes
            && self.app.confirm.is_none()
            && selected.is_some_and(|process| process.owner.note().is_none())
    }

    pub(super) fn menus(&self) -> MenuBar {
        let end = MenuItem::action("End process", EndProcess).disabled(!self.can_end());
        let sorts = Column::all().into_iter().filter_map(|column| {
            let key = column.sort_key()?;
            let sort = MenuItem::action(format!("Sort by {}", column.label()), SortBy(key));
            Some(sort.checked(self.app.sort == key))
        });
        let view = Menu::new("View").items(sorts);
        MenuBar::new([
            Menu::new("Process").items([end]),
            view.disabled(self.app.view != View::Processes),
        ])
    }

    /// The window's root, which does what the menus and their key say.
    pub(super) fn root(&self, cx: &mut Context<Self>) -> Div {
        Frame::root(cx)
            .key_context("Monitor")
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &EndProcess, _, cx| {
                if this.can_end() {
                    this.app.confirm = this.app.selected;
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, SortBy(key): &SortBy, _, cx| {
                this.app.sort = *key;
                cx.notify();
            }))
    }
}
