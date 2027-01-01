//! The popup's contents: a column of the menu's entries, with a submenu
//! opening beside its row as a popup of its own.

use derisk_words::t;
use std::sync::Arc;

use derisk_bar::{MenuEntry, MenuMark};
use gpui::{
    AnyElement, AnyWindowHandle, AppContext as _, Context, InteractiveElement as _, IntoElement,
    ParentElement, Render, Role, SharedString, StatefulInteractiveElement as _, StyleRefinement,
    Styled, Subscription, Window, div, prelude::FluentBuilder as _, px,
};
use mcsapi_components_gpui::{HanFonts, Measure, ScrollArea, Tokens, ui::EntryMark};

use super::{Owner, child::Child, look::MenuLook, measure::Part};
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
    pub(super) child: Child,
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
            .h(Part::Row.size())
            .px(Part::Pad.size())
            .rounded(colours.corners[0])
            .flex()
            .items_center()
            .justify_between()
            .gap(Measure::space(10.0))
            .text_color(colours.ink)
            .child(self.spots.track(index));
        let picked =
            move |style: StyleRefinement| style.bg(colours.hover).text_color(colours.hover_ink);
        match entry {
            MenuEntry::Separator => div()
                .h(Part::Separator.size())
                .pt(Measure::space(4.0))
                .child(div().h(px(1.0)).bg(colours.line))
                .into_any_element(),
            MenuEntry::Submenu { label, entries } => {
                let entries = entries.clone();
                let keyed = entries.clone();
                let open = self.child.is_open_at(index);
                base.named(Role::MenuItem, label.clone())
                    .aria_expanded(open)
                    .cursor_pointer()
                    .tab_index(0)
                    .focus_visible(picked)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_child(index, keyed.clone(), window, cx);
                    }))
                    .hover(picked)
                    .child(label.clone())
                    .child("▸")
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
                mark,
            } => {
                let (id, enabled) = (id.clone(), *enabled);
                let mark = mark.map(|mark| match mark {
                    MenuMark::Switch(on) => EntryMark::Switch(on),
                    MenuMark::Choice(on) => EntryMark::Choice(on),
                });
                let marks = Tokens::get(cx).marks();
                let end = div()
                    .flex()
                    .items_center()
                    .gap(Measure::space(10.0))
                    .children(shortcut.clone())
                    .children(mark.map(|mark| mark.draw(&marks)));
                let row = base
                    .named(mark.map_or(Role::MenuItem, EntryMark::role), label.clone())
                    .when_some(mark, |row, mark| row.aria_toggled(mark.is_on().into()))
                    .child(label.clone())
                    .child(end);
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
        let rows: Vec<_> = rows.collect();
        HanFonts::apply(div(), cx)
            .id("menu")
            .named(Role::Menu, t!("Menu"))
            .size_full()
            .p(Part::Margin.size())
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
                    .bar_outside(Part::Margin.pixels())
                    .gap(Part::Gap.size())
                    .when(self.scrolls, |rows| rows.pr(Part::Bar.size()))
                    .children(rows),
            )
    }
}
