//! The popup's contents: a column of the menu's entries, with a submenu
//! opening beside its row as a popup of its own.

use derisk_words::t;
use std::sync::Arc;

use derisk_bar::MenuEntry;
use gpui::{
    AnyElement, AnyWindowHandle, AppContext as _, Context, InteractiveElement as _, IntoElement,
    ParentElement, Render, Role, SharedString, StatefulInteractiveElement as _, StyleRefinement,
    Styled, Subscription, Window, div, prelude::FluentBuilder as _, px,
};
use mcsapi_components_gpui::ScrollArea;

use super::{
    Owner,
    look::MenuLook,
    measure::{BAR, GAP, MARGIN, MARK, PAD, ROW, SEPARATOR, marked},
};
use crate::bar::{look::Look, spots::Spots, wire::Wire};
use derisk_gpui_kit::{say::Named, walk::Stops};

/// The popup's root: a column of the menu's entries.
pub struct MenuView {
    pub(super) link: Arc<dyn Wire>,
    pub(super) owner: Owner,
    pub(super) entries: Vec<MenuEntry>,
    pub(super) colours: MenuLook,
    pub(super) look: Look,
    /// The menu this one is a submenu of, which a pick closes too.
    pub(super) parent: Option<AnyWindowHandle>,
    /// The submenu that is open, and which row opened it.
    pub(super) child: Option<(usize, AnyWindowHandle)>,
    pub(super) spots: Spots,
    pub(super) stops: Stops,
    /// Whether it is lower than its rows.
    pub(super) scrolls: bool,
    /// How high a menu may be.
    pub(super) room: f32,
    /// The keys that walk it.
    pub(super) _walk: Subscription,
}

impl MenuView {
    /// The row for `entry`, the `index`th of the menu.
    fn row(&self, index: usize, entry: &MenuEntry, cx: &mut Context<Self>) -> AnyElement {
        let colours = self.colours;
        let id = SharedString::from(format!("row-{index}"));
        let base = div()
            .id(id)
            .relative()
            .h(px(ROW))
            .px(px(PAD))
            .rounded(colours.corners[0])
            .flex()
            .items_center()
            .justify_between()
            .gap(px(10.0))
            .text_color(colours.ink)
            .child(self.spots.track(index));
        // Every label starts at the same place, after its mark.
        let marked = marked(&self.entries);
        let named = |label: &str, on: bool| {
            let mark = div().flex_none().w(px(MARK)).children(on.then_some("✓"));
            div()
                .flex()
                .children(marked.then_some(mark))
                .child(label.to_owned())
        };
        let picked =
            move |style: StyleRefinement| style.bg(colours.hover).text_color(colours.hover_ink);
        match entry {
            MenuEntry::Separator => div()
                .h(px(SEPARATOR))
                .pt(px(4.0))
                .child(div().h(px(1.0)).bg(colours.line))
                .into_any_element(),
            MenuEntry::Submenu { label, entries } => {
                let entries = entries.clone();
                let keyed = entries.clone();
                let open = matches!(self.child, Some((row, _)) if row == index);
                base.named(Role::MenuItem, label.clone())
                    .aria_expanded(open)
                    .cursor_pointer()
                    .tab_index(0)
                    .focus_visible(picked)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_child(index, keyed.clone(), window, cx);
                    }))
                    .hover(picked)
                    .child(named(label, false))
                    .child(div().text_color(colours.weak).child("▸"))
                    .on_hover(cx.listener(move |this, hovered: &bool, window, cx| {
                        if *hovered {
                            this.open_child(index, entries.clone(), window, cx);
                        }
                    }))
                    .into_any_element()
            }
            MenuEntry::Item {
                id,
                label,
                shortcut,
                enabled,
                checked,
            } => {
                let (id, enabled) = (id.clone(), *enabled);
                let row = base.named(Role::MenuItem, label.clone());
                let row = row
                    .when_some(*checked, |row, on| row.aria_toggled(on.into()))
                    .child(named(label, *checked == Some(true)));
                let row = row.children(
                    shortcut
                        .clone()
                        .map(|keys| div().text_color(colours.weak).child(keys)),
                );
                if !enabled {
                    return row.text_color(colours.weak).into_any_element();
                }
                row.cursor_pointer()
                    .tab_index(0)
                    .focus_visible(picked)
                    .hover(picked)
                    .on_hover(cx.listener(move |this, hovered: &bool, window, cx| {
                        if *hovered {
                            this.close_child(window, cx);
                        }
                    }))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let link = Arc::clone(&this.link);
                        let press = this.owner.press(id.clone());
                        std::thread::spawn(move || link.press(&press));
                        if let Some(parent) = this.parent {
                            let _ = cx.update_window(parent, |_, window, _| window.remove_window());
                        }
                        window.remove_window();
                    }))
                    .into_any_element()
            }
        }
    }
}

impl Render for MenuView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entries = self.entries.clone();
        let colours = self.colours;
        self.stops.follow(entries.len(), window, cx);
        let rows = entries.iter().enumerate();
        let rows = rows.map(|(index, entry)| self.stops.hold(index, self.row(index, entry, cx)));
        div()
            .id("menu")
            .named(Role::Menu, t!("Menu"))
            .size_full()
            .p(px(MARGIN))
            .bg(colours.fill)
            .text_color(colours.ink)
            .font_family(self.look.font.clone())
            .text_size(px(self.look.size))
            .border_1()
            .border_color(colours.line)
            .rounded(colours.corners[1])
            .flex()
            .flex_col()
            .child(
                ScrollArea::down("rows")
                    .track(&self.stops.list)
                    .bar_outside(MARGIN)
                    .gap(px(GAP))
                    .when(self.scrolls, |rows| rows.pr(px(BAR)))
                    .children(rows.collect::<Vec<_>>()),
            )
    }
}
