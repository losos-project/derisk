//! The sidebar of a narrow window: the bar that opens it, and how it lies over
//! the page while it is open. Both are at the bottom, where a thumb reaches.

use derisk_words::t;
use gpui::{
    AnyElement, App, Div, IntoElement, Role, SharedString, Stateful, Window, div, prelude::*, px,
};
use mcsapi_components_gpui::{ButtonSize, Measure, Tokens};

use super::{CloseSidebar, Sidebar};
use crate::{glyph::Glyphs, say::Named as _};

impl Sidebar {
    /// The body of a narrow window: `page` over the bar that opens `list`,
    /// with `ends` at the right of it.
    #[must_use]
    pub fn under(
        &self,
        glyphs: &Glyphs,
        list: AnyElement,
        page: impl IntoElement,
        ends: Vec<AnyElement>,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        self.take_keyboard(window, cx);
        let here = self.here.take();
        let opened = self.open.get();
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(div().flex_1().min_h_0().flex().flex_col().child(page))
            .child(self.bar(glyphs, here, ends, cx))
            .when(opened, |body| {
                body.child(self.scrim(cx)).child(self.drawer(list, cx))
            })
    }

    /// Takes the keyboard while it is open, and gives it back after.
    pub(super) fn take_keyboard(&self, window: &mut Window, cx: &mut App) {
        let (from, to) = if self.open.get() {
            (&self.home, &self.focus)
        } else {
            (&self.focus, &self.home)
        };
        if from.is_focused(window) {
            window.focus(to, cx);
        }
    }

    fn bar(
        &self,
        glyphs: &Glyphs,
        here: Option<SharedString>,
        ends: Vec<AnyElement>,
        cx: &App,
    ) -> Div {
        let tokens = Tokens::get(cx);
        let hover = tokens.hover;
        let sidebar = self.clone();
        let here = here.unwrap_or_else(|| t!("Sidebar").into());
        // Under the open sidebar its name would be there twice.
        let here = (!self.open.get()).then_some(here);
        let name = div().min_w_0().truncate().children(here);
        let button = div()
            .id("sidebar-open")
            .named(Role::Button, t!("Sidebar"))
            .flex_1()
            .min_w_0()
            .h(Measure::control(ButtonSize::Icon.height()))
            .flex()
            .items_center()
            .gap(Measure::space(8.0))
            .px(Measure::space(10.0))
            .rounded(tokens.radius)
            .cursor_pointer()
            .hover(move |style| style.bg(hover))
            .on_click(move |_, window, cx| {
                sidebar.open.set(true);
                window.focus(&sidebar.focus, cx);
                window.refresh();
            })
            .child(glyphs.entry("sidebar-expand-left", cx))
            .child(name);
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap(Measure::space(4.0))
            .px(Measure::space(8.0))
            .py(Measure::space(6.0))
            .border_t_1()
            .border_color(tokens.border)
            .child(button)
            .children(ends)
    }

    /// What dims the page. A press on it folds the sidebar.
    fn scrim(&self, cx: &App) -> Stateful<Div> {
        let sidebar = self.clone();
        div()
            .id("sidebar-scrim")
            .occlude()
            .absolute()
            .inset_0()
            .bg(Tokens::get(cx).overlay)
            .on_click(move |_, window, _| {
                sidebar.fold();
                window.refresh();
            })
    }

    fn drawer(&self, list: AnyElement, cx: &App) -> Stateful<Div> {
        let sidebar = self.clone();
        div()
            .id("sidebar")
            .key_context("Sidebar")
            .track_focus(&self.focus)
            .on_action(move |_: &CloseSidebar, window, _| {
                sidebar.fold();
                window.refresh();
            })
            .occlude()
            .absolute()
            .top(px(0.0))
            .bottom(px(0.0))
            .left(px(0.0))
            .flex()
            .bg(Tokens::get(cx).background)
            .child(list)
    }
}
