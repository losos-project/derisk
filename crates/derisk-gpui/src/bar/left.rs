//! The bar's left side: the overview and search, then the focused window's
//! buttons and title.

use derisk_bar::{Drag, Focused, Press};
use gpui::{
    AnyElement, Context, InteractiveElement as _, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, SharedString, StatefulInteractiveElement as _, Styled, div, px,
};
use mcsapi_components_gpui::ui::{Icon, IconName, IconSize};

use super::{Bar, menu::Owner, parts::Parts};

impl Bar {
    pub(super) fn left(&self, parts: &Parts, cx: &mut Context<Self>) -> AnyElement {
        let mut left = div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(
                parts
                    .tool("overview", IconName::Blocks)
                    .on_click(cx.listener(|this, _, _, cx| this.press(Press::Overview, cx))),
            )
            .children(self.bar.search.then(|| {
                parts
                    .tool("search", IconName::MagnifyingGlass)
                    .on_click(cx.listener(|this, _, _, cx| this.press(Press::Search, cx)))
            }));
        if let Some(focused) = &self.bar.focused {
            left = left.child(Self::controls(parts, focused, cx));
        }
        let owner = self.bar.focused.as_ref().map(|focused| focused.window);
        let app_menu = self.bar.app_menu.clone().zip(owner).map(|(menu, window)| {
            parts.tool("app-menu", IconName::ChevronDown).on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, window_, cx| {
                    this.open_menu(
                        Owner::Window(window),
                        menu.entries.clone(),
                        event.position,
                        window_,
                        cx,
                    );
                }),
            )
        });
        let menus = self
            .bar
            .menus
            .iter()
            .enumerate()
            .filter_map(|(index, menu)| {
                let window = owner?;
                let entries = menu.entries.clone();
                Some(
                    div()
                        .id(SharedString::from(format!("menu-{index}")))
                        .flex_none()
                        .px(px(8.0))
                        .h(px(26.0))
                        .flex()
                        .items_center()
                        .rounded(parts.tokens.radius)
                        .cursor_pointer()
                        .hover({
                            let hover = parts.tokens.hover;
                            move |style| style.bg(hover)
                        })
                        .child(menu.title.clone())
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, event: &MouseDownEvent, window_, cx| {
                                this.open_menu(
                                    Owner::Window(window),
                                    entries.clone(),
                                    event.position,
                                    window_,
                                    cx,
                                );
                            }),
                        ),
                )
            });
        left.children(app_menu)
            .children(menus.collect::<Vec<_>>())
            .into_any_element()
    }

    /// Close, Minimize and Maximize, in that order, then what is shown of
    /// the window: its icon and its title, which moves it when dragged and
    /// maximizes it on a double click.
    fn controls(parts: &Parts, focused: &Focused, cx: &mut Context<Self>) -> AnyElement {
        let window = focused.window;
        let button = |id: &'static str, icon: IconName, press: Press, cx: &mut Context<Self>| {
            parts
                .tool(id, icon)
                .on_click(cx.listener(move |this, _, _, cx| this.press(press.clone(), cx)))
        };
        let machine = focused
            .machine
            .as_ref()
            .map(|machine| Parts::pill(machine.name.clone(), machine.rgb));
        let icon = focused
            .icon
            .as_ref()
            .map(|path| Icon::from_path(SharedString::from(path.clone())).size(IconSize::Small));
        let title = div()
            .id("title")
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .items_center()
            .gap(px(6.0))
            .cursor_grab()
            .children(icon)
            .children(machine)
            .child(
                div()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(focused.title.clone()),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    if event.click_count >= 2 {
                        this.press(Press::Maximize { window }, cx);
                        return;
                    }
                    this.dragging = true;
                    let (x, y) = Self::whole(event.position);
                    this.press(
                        Press::Title {
                            drag: Drag::Start,
                            x,
                            y,
                        },
                        cx,
                    );
                }),
            );
        div()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(4.0))
            .child(button(
                "close",
                IconName::GenericClose,
                Press::Close { window },
                cx,
            ))
            .child(button(
                "minimize",
                IconName::GenericMinimize,
                Press::Minimize { window },
                cx,
            ))
            .child(button(
                "maximize",
                IconName::GenericMaximize,
                Press::Maximize { window },
                cx,
            ))
            .child(div().w(px(4.0)))
            .child(title)
            .into_any_element()
    }

    /// A position in the window, as the whole pixels the session takes.
    /// The panel is at the screen's top left, so they are screen positions.
    pub(super) fn whole(position: gpui::Point<gpui::Pixels>) -> (i32, i32) {
        (
            f32::from(position.x).round() as i32,
            f32::from(position.y).round() as i32,
        )
    }
}
