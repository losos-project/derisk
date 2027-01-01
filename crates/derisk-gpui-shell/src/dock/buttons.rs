//! The buttons at the bottom edge: the overview, the search and the menu of
//! the app in front.

use derisk_words::t;
use gpui::{
    AnyElement, Context, Div, InteractiveElement as _, IntoElement, ParentElement, Role, Stateful,
    StatefulInteractiveElement as _, Styled, div, prelude::FluentBuilder as _, px,
};
use mcsapi_components_gpui::{Measure, Tokens};

use super::{Dock, DockView, Over, Reply};
use derisk_gpui_kit::say::Named;
impl DockView {
    /// The overview, the search and the app's actions.
    pub(super) fn buttons(
        &self,
        dock: &Dock,
        tokens: &Tokens,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let button = |name: &'static str, icon: AnyElement, over: Over| -> Stateful<Div> {
            let (hover, on) = (tokens.hover, dock.over == over);
            div()
                .id(name)
                .named(Role::Button, name)
                .aria_expanded(on)
                .tab_index(0)
                .flex_1()
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .when(on, |button| button.bg(hover))
                .hover(move |style| style.bg(hover))
                .focus_visible(move |style| style.bg(hover))
                .child(icon)
        };
        let glyph = |icon| {
            self.glyphs
                .show(icon, 20.0, tokens.foreground)
                .into_any_element()
        };
        let (open, none) = (self.is_open(), dock.menus.is_empty());
        let overview = button(t!("Overview"), glyph("view-app-grid"), Over::Overview)
            .on_click(cx.listener(|this, _, _, _| this.press(Reply::Overview)));
        let search = button(t!("Search"), glyph("system-search"), Over::Search)
            .on_click(cx.listener(|this, _, _, _| this.press(Reply::Search)));
        let actions = button(t!("Menu"), Self::lines(tokens), Over::Actions);
        let actions = if none {
            actions.opacity(0.4)
        } else {
            actions.on_click(cx.listener(move |this, event, _, _| this.toggle(event, !open)))
        };
        let row = div().flex_none().w_full().h(px(dock.sizes.buttons)).flex();
        let row = row.border_t_1().border_color(tokens.border);
        Self::pulls(row.child(overview).child(search).child(actions), cx).into_any_element()
    }

    /// Three lines over each other. Icon themes draw a menu as three dots.
    fn lines(tokens: &Tokens) -> AnyElement {
        let ink = tokens.foreground;
        let line = move || div().w(px(18.0)).h(px(2.0)).rounded_full().bg(ink);
        let lines = div().flex().flex_col().gap(Measure::space(5.0));
        lines.children([line(), line(), line()]).into_any_element()
    }

    /// A button pressed, unless the press pulled the actions up.
    fn press(&mut self, reply: Reply) {
        self.release();
        self.reply(reply);
    }
}
