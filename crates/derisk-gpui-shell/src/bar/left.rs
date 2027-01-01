//! The bar's left side: the overview and search, then the focused window's
//! buttons and title.

use derisk_bar::{Focused, Press};
use derisk_words::t;
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, StatefulInteractiveElement as _, Styled, div,
    px,
};
use mcsapi_components_gpui::Measure;

use super::{Bar, look::Look, parts::flat};
use derisk_gpui_kit::say::Reads as _;

impl Bar {
    pub(super) fn left(&self, look: &Look, width: f32, cx: &mut Context<Self>) -> AnyElement {
        if self.content.room.is_tight() {
            return self.name(look);
        }
        let overview = flat("overview", t!("Overview"), look)
            .child(self.glyphs.show("view-app-grid", 16.0, look.ink))
            .on_click(cx.listener(|this, _, _, cx| this.press(Press::Overview, cx)));
        // The search button wears a ring while nothing has the keyboard.
        let ring = self.content.focused.is_none() && !self.content.palette;
        let search = self.content.search.then(|| {
            flat("search", t!("Search"), look)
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
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .items_center()
            .gap(Measure::space(12.0))
            .child(overview)
            .children(search)
            .children(
                self.content
                    .focused
                    .as_ref()
                    .map(|focused| self.controls(focused, look, width, cx)),
            )
            .into_any_element()
    }

    /// The focused window's app, which is all that a narrow bar has room for.
    fn name(&self, look: &Look) -> AnyElement {
        let focused = self.content.focused.as_ref();
        let name = focused.map(|focused| {
            div()
                .truncate()
                .text_color(look.strong)
                .reads("title", focused.title.clone())
        });
        div().flex_1().min_w_0().children(name).into_any_element()
    }

    /// Close, Minimize and Maximize, in that order, then what is shown of
    /// the window, which moves it when dragged, opens its app's menu when
    /// clicked and maximizes it on a double click.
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
            .gap(Measure::space(4.0))
            .child(button(
                t!("Close"),
                "window-close",
                Press::Close { window },
                cx,
            ))
            .child(button(
                t!("Minimize"),
                "window-minimize",
                Press::Minimize { window },
                cx,
            ))
            .child(button(
                t!("Maximize"),
                "window-maximize",
                Press::Maximize { window },
                cx,
            ));
        div()
            .min_w_0()
            .h_full()
            .flex()
            .items_center()
            .child(buttons)
            .child(self.title(focused, look, width, cx))
            .into_any_element()
    }
}
