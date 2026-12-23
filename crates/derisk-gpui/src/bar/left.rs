//! The bar's left side: the overview and search, then the focused window's
//! buttons and title, then its menus.

use derisk_bar::{Focused, Press};
use gpui::{
    AnyElement, ClickEvent, Context, InteractiveElement as _, IntoElement, MouseButton,
    MouseDownEvent, ParentElement, Role, SharedString, StatefulInteractiveElement as _, Styled,
    div, px,
};

use super::{Bar, look::Look, menu::Owner, parts::flat};
use crate::say::Named;

impl Bar {
    pub(super) fn left(&self, look: &Look, width: f32, cx: &mut Context<Self>) -> AnyElement {
        let overview = flat("overview", "Overview", look)
            .child(self.glyphs.show("view-app-grid", 16.0, look.ink))
            .on_click(cx.listener(|this, _, _, cx| this.press(Press::Overview, cx)));
        // The search button wears a ring while nothing has the keyboard.
        let ring = self.bar.focused.is_none() && !self.bar.palette;
        let search = self.bar.search.then(|| {
            flat("search", "Search", look)
                .relative()
                .child(self.glyphs.show("system-search", 16.0, look.ink))
                .children(ring.then(|| {
                    div()
                        .absolute()
                        .top(px(-3.0))
                        .left(px(-3.0))
                        .size(px(22.0))
                        .rounded_full()
                        .border(px(2.5))
                        .border_color(look.accent)
                }))
                .on_click(cx.listener(|this, _, _, cx| this.press(Press::Search, cx)))
        });
        div()
            .flex_none()
            .h_full()
            .flex()
            .items_center()
            .gap(px(12.0))
            .child(overview)
            .children(search)
            .children(
                self.bar
                    .focused
                    .as_ref()
                    .map(|focused| self.controls(focused, look, width, cx)),
            )
            .into_any_element()
    }

    /// Close, Minimize and Maximize, in that order, then what is shown of
    /// the window, which moves it when dragged, opens its app's menu when
    /// clicked and maximizes it on a double click, then its menus.
    fn controls(
        &self,
        focused: &Focused,
        look: &Look,
        width: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let window = focused.window;
        let button = |name: &'static str, icon: &str, press: Press, cx: &mut Context<Self>| {
            flat(name, name, look)
                .child(self.glyphs.show(icon, 14.0, look.ink))
                .on_click(cx.listener(move |this, _, _, cx| this.press(press.clone(), cx)))
        };
        let buttons = div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(4.0))
            .child(button("Close", "window-close", Press::Close { window }, cx))
            .child(button(
                "Minimize",
                "window-minimize",
                Press::Minimize { window },
                cx,
            ))
            .child(button(
                "Maximize",
                "window-maximize",
                Press::Maximize { window },
                cx,
            ));
        let menus = self.bar.menus.iter().enumerate().map(|(index, menu)| {
            let entries = menu.entries.clone();
            let keyed = entries.clone();
            let focused = look.hover;
            div()
                .id(SharedString::from(format!("menu-{index}")))
                .named(Role::MenuItem, menu.title.clone())
                .flex_none()
                .relative()
                .ml(px(if index == 0 { 6.0 } else { 12.0 }))
                .h(px(18.0))
                .px(px(4.0))
                .flex()
                .items_center()
                .rounded(px(2.0))
                .bg(look.menu)
                .cursor_pointer()
                .tab_index(0)
                .focus_visible(move |style| style.bg(focused))
                .hover({
                    let hover = look.hover;
                    move |style| style.bg(hover)
                })
                .child(self.spots.track(index))
                .child(menu.title.clone())
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _: &MouseDownEvent, window_, cx| {
                        let at = this.spots.bounds(index);
                        this.open_menu(Owner::Window(window), entries.clone(), at, window_, cx);
                    }),
                )
                .on_click(cx.listener(move |this, event: &ClickEvent, window_, cx| {
                    // The mouse opened it as it went down.
                    if event.is_keyboard() {
                        let at = this.spots.bounds(index);
                        this.open_menu(Owner::Window(window), keyed.clone(), at, window_, cx);
                    }
                }))
        });
        let menus = menus.collect::<Vec<_>>();
        div()
            .flex_none()
            .h_full()
            .flex()
            .items_center()
            .child(buttons)
            .child(self.title(focused, look, width, cx))
            .children(menus)
            .into_any_element()
    }
}
