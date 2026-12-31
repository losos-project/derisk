//! The menu of a right click on an entry, or beside them.

use std::path::Path;

use gpui::{
    AnyElement, Context, DismissEvent, Entity, Focusable as _, IntoElement, MenuItem,
    ParentElement, Pixels, Point, Subscription, Window, anchored, deferred, px,
};
use mcsapi_components_gpui::ui::ContextMenu;

use super::{Files, menu_items::Items};

/// The open menu, and where the click was.
pub(super) struct RightClick {
    menu: Entity<ContextMenu>,
    position: Point<Pixels>,
    _dismissed: Subscription,
}

impl Files {
    /// Opens the menu for `entry`, which the click selects unless it is
    /// selected already, or for the folder without one.
    pub(super) fn right_click(
        &mut self,
        entry: Option<&Path>,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(browser) = &mut self.app.browser else {
            return;
        };
        match entry {
            Some(path) if browser.is_selected(path) => {}
            Some(path) => browser.select(path, false),
            None => browser.clear_selection(),
        }
        let items = self.right_click_items(entry.is_some());
        let files = self.focus.clone();
        let menu = ContextMenu::build(window, cx, |menu, _, _| {
            items.into_iter().fold(menu.context(files), Self::with_item)
        });
        window.focus(&menu.focus_handle(cx), cx);
        let dismissed = cx.subscribe_in(&menu, window, |this, _, _: &DismissEvent, window, cx| {
            this.right_click = None;
            if window.focused(cx).is_none() {
                window.focus(&this.focus, cx);
            }
            cx.notify();
        });
        self.right_click = Some(RightClick {
            menu,
            position,
            _dismissed: dismissed,
        });
        cx.notify();
    }

    fn right_click_items(&self, on_entry: bool) -> Vec<MenuItem> {
        let items = Items::of(self);
        let mut shown = Vec::new();
        if on_entry {
            shown.extend(items.change());
            shown.push(MenuItem::separator());
            shown.extend(items.take());
            shown.push(items.paste());
            shown.push(MenuItem::separator());
            shown.push(items.trash());
        } else {
            shown.extend(items.create());
            shown.push(MenuItem::separator());
            shown.push(items.paste());
            shown.push(MenuItem::separator());
            shown.push(items.hidden());
        }
        shown
    }

    fn with_item(menu: ContextMenu, item: MenuItem) -> ContextMenu {
        match item {
            MenuItem::Action {
                name,
                action,
                checked,
                disabled,
                ..
            } => menu.action_checked_with_disabled(name, action, checked, disabled),
            _ => menu.separator(),
        }
    }

    /// The open menu, over everything else.
    pub(super) fn right_click_menu(&self) -> Option<AnyElement> {
        let open = self.right_click.as_ref()?;
        let menu = anchored()
            .position(open.position)
            .snap_to_window_with_margin(px(8.0))
            .child(open.menu.clone());
        Some(deferred(menu).with_priority(1).into_any_element())
    }
}
