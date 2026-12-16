//! The popup's contents: a column of the menu's entries.

use std::sync::Arc;

use derisk_bar::MenuEntry;
use gpui::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement, Render, SharedString,
    StatefulInteractiveElement as _, Styled, Window, div, px,
};
use mcsapi_components_gpui::Tokens;

use super::{super::wire::Wire, Owner};

/// The popup's root: a column of the menu's entries.
pub struct MenuView {
    pub(super) link: Arc<dyn Wire>,
    pub(super) owner: Owner,
    pub(super) entries: Vec<MenuEntry>,
}

impl MenuView {
    /// How many pixels the entries need: wide enough for the longest label
    /// and shortcut, and a row for each, nested ones included.
    pub(super) fn measure(entries: &[MenuEntry]) -> (f32, f32) {
        let rows = |entries: &[MenuEntry]| entries.iter().map(Self::rows).sum::<f32>();
        let width = entries.iter().map(Self::width).fold(160.0_f32, f32::max);
        (width + 24.0, rows(entries) + 8.0)
    }

    fn width(entry: &MenuEntry) -> f32 {
        let text = |s: &str| s.chars().count() as f32 * 7.5;
        match entry {
            MenuEntry::Item {
                label, shortcut, ..
            } => text(label) + shortcut.as_deref().map_or(0.0, |s| text(s) + 24.0),
            MenuEntry::Submenu { label, entries } => {
                entries.iter().map(Self::width).fold(text(label), f32::max) + 16.0
            }
            MenuEntry::Separator => 0.0,
        }
    }

    fn rows(entry: &MenuEntry) -> f32 {
        match entry {
            MenuEntry::Item { .. } => 28.0,
            MenuEntry::Submenu { entries, .. } => {
                28.0 + entries.iter().map(Self::rows).sum::<f32>()
            }
            MenuEntry::Separator => 9.0,
        }
    }

    fn entry(
        &self,
        entry: &MenuEntry,
        depth: f32,
        path: &str,
        tokens: Tokens,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        match entry {
            MenuEntry::Separator => div()
                .my(px(4.0))
                .h(px(1.0))
                .bg(tokens.border)
                .into_any_element(),
            MenuEntry::Submenu { label, entries } => div()
                .flex()
                .flex_col()
                .child(
                    div()
                        .h(px(28.0))
                        .px(px(12.0 + depth))
                        .flex()
                        .items_center()
                        .text_color(tokens.muted_foreground)
                        .child(label.clone()),
                )
                .children(entries.iter().enumerate().map(|(index, entry)| {
                    self.entry(entry, depth + 12.0, &format!("{path}.{index}"), tokens, cx)
                }))
                .into_any_element(),
            MenuEntry::Item {
                id,
                label,
                shortcut,
                enabled,
            } => {
                let (id, enabled) = (id.clone(), *enabled);
                let row = div()
                    .id(SharedString::from(format!("item-{path}")))
                    .h(px(28.0))
                    .px(px(12.0 + depth))
                    .rounded(tokens.radius)
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(24.0))
                    .child(label.clone())
                    .children(
                        shortcut
                            .clone()
                            .map(|keys| div().text_color(tokens.muted_foreground).child(keys)),
                    );
                if !enabled {
                    return row.text_color(tokens.muted_foreground).into_any_element();
                }
                let hover = tokens.hover;
                row.cursor_pointer()
                    .hover(move |style| style.bg(hover))
                    .on_click(cx.listener(move |this, _, window, _| {
                        let link = Arc::clone(&this.link);
                        let press = this.owner.press(id.clone());
                        std::thread::spawn(move || link.press(&press));
                        window.remove_window();
                    }))
                    .into_any_element()
            }
        }
    }
}

impl Render for MenuView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = Tokens::get(cx);
        let entries = self.entries.clone();
        div()
            .size_full()
            .py(px(4.0))
            .px(px(4.0))
            .bg(tokens.card)
            .text_color(tokens.foreground)
            .text_size(px(13.0))
            .border_1()
            .border_color(tokens.border)
            .rounded(tokens.card_radius())
            .flex()
            .flex_col()
            .children(
                entries
                    .iter()
                    .enumerate()
                    .map(|(index, entry)| self.entry(entry, 0.0, &index.to_string(), tokens, cx)),
            )
    }
}
