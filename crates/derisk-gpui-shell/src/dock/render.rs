//! Drawing the dock: the three buttons, and over them the menus side by side
//! or the handle of the panel they are in.

use derisk_words::t;
use gpui::{
    AnyElement, ClickEvent, Context, Div, InteractiveElement as _, IntoElement, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Render, Role, SharedString,
    StatefulInteractiveElement as _, Styled, Window, canvas, div, prelude::FluentBuilder as _, px,
};
use mcsapi_components_gpui::{Measure, Tokens};

use super::{Dock, DockView};
use crate::overlay::{Fit, Title};
use derisk_gpui_kit::{frame::Frame, login::LoginLook, say::Named};

impl Render for DockView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // What stands at the bottom stays there while the window grows.
        let root = Frame::root(cx).justify_end();
        let Some(dock) = self.dock.clone() else {
            return root;
        };
        let tokens = Tokens::get(cx);
        let state = format!("{} {}", dock.is_open(), dock.sizes.width);
        let list = dock
            .is_open()
            .then(|| self.list(&dock, &tokens, window, cx));
        root.bg(tokens.card)
            .line_height(gpui::relative(LoginLook::LEADING))
            .child(
                div()
                    .id("dock")
                    .named(Role::Toolbar, t!("Actions"))
                    .relative()
                    .flex_none()
                    .w(px(dock.sizes.width))
                    .flex()
                    .flex_col()
                    .child(Self::follow(cx))
                    .when(!dock.standing, |panel| {
                        panel.children(self.handle(&dock, &tokens, cx))
                    })
                    .children(list)
                    .when(dock.standing, |panel| {
                        panel.child(self.titles(&dock, &tokens, cx))
                    })
                    .child(self.buttons(&dock, &tokens, cx))
                    .child(Fit::around(0.0, move || Title::of::<Self>(&state))),
            )
    }
}

impl DockView {
    /// Follows a pull wherever it goes.
    fn follow(cx: &Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        canvas(
            |_, _, _| (),
            move |_, (), window, _| {
                let moved = view.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, _, _, cx| {
                    moved.update(cx, |this, _| this.drag(event.position.y));
                });
                let released = view.clone();
                window.on_mouse_event(move |_: &MouseUpEvent, _, window, cx| {
                    // After the click on what it is on.
                    let released = released.clone();
                    window.defer(cx, move |_, cx| {
                        released.update(cx, |this, _| this.release());
                    });
                });
            },
        )
        .absolute()
        .size_full()
    }

    /// `part`, where a press may pull the actions up or fold them.
    pub(super) fn pulls(part: Div, cx: &Context<Self>) -> Div {
        part.on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, event: &MouseDownEvent, _, _| this.grab(event.position.y)),
        )
    }

    /// What the panel is pulled up by, at its top.
    fn handle(&self, dock: &Dock, tokens: &Tokens, cx: &mut Context<Self>) -> Option<AnyElement> {
        if dock.menus.is_empty() {
            return None;
        }
        let open = self.is_open();
        let grip = div()
            .w(px(36.0))
            .h(Measure::space(4.0))
            .rounded_full()
            .bg(tokens.foreground);
        let handle = div()
            .id("handle")
            .named(Role::Button, t!("Actions"))
            .aria_expanded(open)
            .tab_index(0)
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .child(grip)
            .on_click(cx.listener(move |this, event, _, _| this.toggle(event, !open)));
        let row = div().flex_none().w_full().h(px(dock.sizes.actions));
        let row = row.border_t_1().border_color(tokens.border).child(handle);
        Some(Self::pulls(row, cx).into_any_element())
    }

    /// A click that was not a pull, or a key.
    pub(super) fn toggle(&mut self, event: &ClickEvent, open: bool) {
        if event.is_keyboard() || self.release() {
            self.open(open);
        }
    }

    /// The menus side by side, each as wide as the others.
    fn titles(&self, dock: &Dock, tokens: &Tokens, cx: &mut Context<Self>) -> AnyElement {
        let (hover, open) = (tokens.hover, self.is_open());
        let titles = dock.menus.iter().enumerate().map(|(index, menu)| {
            let chosen = open && self.chosen == Some(index);
            div()
                .id(SharedString::from(format!("menu-{index}")))
                .named(Role::MenuItem, menu.title.clone())
                .aria_expanded(chosen)
                .tab_index(0)
                .flex_1()
                .min_w_0()
                .h_full()
                .px(Measure::space(8.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .when(chosen, |title| title.bg(hover))
                .hover(move |style| style.bg(hover))
                .focus_visible(move |style| style.bg(hover))
                .child(div().min_w_0().truncate().child(menu.title.clone()))
                .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                    if event.is_keyboard() || this.release() {
                        this.press_title(index, cx);
                    }
                }))
        });
        let titles = titles.collect::<Vec<_>>();
        let row = div().flex_none().w_full().h(px(dock.sizes.actions)).flex();
        let row = row
            .border_t_1()
            .border_color(tokens.border)
            .children(titles);
        Self::pulls(row, cx).into_any_element()
    }
}
