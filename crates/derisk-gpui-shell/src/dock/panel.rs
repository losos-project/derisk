//! What is pulled up over the dock: the focused app's actions.

use derisk_bar::{Menu, MenuEntry, MenuMark};
use gpui::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement, Role, SharedString,
    StatefulInteractiveElement as _, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use mcsapi_components_gpui::{Collapsible, Measure, ScrollArea, Tokens, ui::EntryMark};

use super::{Dock, DockView, Reply};
use derisk_gpui_kit::say::Named;

impl DockView {
    /// The entries of the chosen menu, or every menu with the chosen one
    /// unfolded, scrolling when they are higher than they may be.
    pub(super) fn list(
        &mut self,
        dock: &Dock,
        tokens: &Tokens,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(owner) = dock.window else {
            return div().into_any_element();
        };
        let rows = if dock.standing {
            let menu = self.chosen.and_then(|index| dock.menus.get(index));
            menu.map_or_else(Vec::new, |menu| {
                Self::rows(owner, &menu.entries, tokens, cx)
            })
        } else {
            let menus = dock.menus.iter().enumerate();
            let menus = menus.map(|(index, menu)| self.folded(owner, index, menu, tokens, cx));
            menus.collect()
        };
        self.stops.follow(rows.len(), window, cx);
        let rows = rows.into_iter().enumerate();
        let rows = rows.map(|(index, row)| self.stops.hold(index, row));
        div()
            .flex_none()
            .w_full()
            .border_t_1()
            .border_color(tokens.border)
            .child(
                ScrollArea::down("actions")
                    .track(&self.stops.list)
                    .up_to(dock.sizes.list())
                    .p(Measure::space(8.0))
                    .children(rows),
            )
            .into_any_element()
    }

    /// One menu, whose entries show while it is the chosen one.
    fn folded(
        &self,
        window: u64,
        index: usize,
        menu: &Menu,
        tokens: &Tokens,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let open = self.chosen == Some(index);
        let choose = cx.listener(move |this, open: &bool, _, cx| {
            this.choose(open.then_some(index));
            cx.notify();
        });
        Collapsible::new(("menu", index), menu.title.clone())
            .held(open, choose)
            .divided()
            .when(open, |folded| {
                folded.children(Self::rows(window, &menu.entries, tokens, cx))
            })
            .into_any_element()
    }

    /// The rows of `entries`, a menu in them folded until it is pressed.
    fn rows(
        window: u64,
        entries: &[MenuEntry],
        tokens: &Tokens,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let entries = entries.iter().enumerate();
        let rows = entries.map(|(index, entry)| match entry {
            MenuEntry::Separator => div()
                .flex_none()
                .my(Measure::space(4.0))
                .h(px(1.0))
                .bg(tokens.border)
                .into_any_element(),
            MenuEntry::Submenu { label, entries } => {
                Collapsible::new(("submenu", index), label.clone())
                    .children(Self::rows(window, entries, tokens, cx))
                    .into_any_element()
            }
            MenuEntry::Item {
                id,
                label,
                enabled,
                mark,
                ..
            } => {
                let row = Self::row(index, label, *mark, tokens);
                if !enabled {
                    return row.opacity(0.5).into_any_element();
                }
                let (hover, item) = (tokens.hover, id.clone());
                row.cursor_pointer()
                    .tab_index(0)
                    .hover(move |style| style.bg(hover))
                    .focus_visible(move |style| style.bg(hover))
                    .on_click(cx.listener(move |this, _, _, _| {
                        let item = item.clone();
                        this.reply(Reply::Pick { window, item });
                    }))
                    .into_any_element()
            }
        });
        rows.collect()
    }

    /// The row of an item, which ends with what it sets.
    fn row(
        index: usize,
        label: &str,
        mark: Option<MenuMark>,
        tokens: &Tokens,
    ) -> gpui::Stateful<gpui::Div> {
        let mark = mark.map(|mark| match mark {
            MenuMark::Switch(on) => EntryMark::Switch(on),
            MenuMark::Choice(on) => EntryMark::Choice(on),
        });
        let role = mark.map_or(Role::MenuItem, EntryMark::role);
        div()
            .id(("item", index))
            .named(role, SharedString::from(label.to_owned()))
            .when_some(mark, |row, mark| row.aria_toggled(mark.is_on().into()))
            .flex_none()
            .w_full()
            .min_h(Measure::control(44.0))
            .px(Measure::space(8.0))
            .gap(Measure::space(12.0))
            .rounded(tokens.radius)
            .flex()
            .items_center()
            .justify_between()
            .child(div().min_w_0().truncate().child(label.to_owned()))
            .children(mark.map(|mark| mark.draw(&tokens.marks())))
    }
}
