//! The list of shortcuts.

use derisk_words::t;
use gpui::{
    Context, Div, InteractiveElement as _, ParentElement, Role, Stateful,
    StatefulInteractiveElement as _, Styled, div, linear_color_stop, linear_gradient, px,
};

use super::{Group, GuideView, Help, PADDING, Press, parts::Parts};
use crate::bar::look::Look;
use derisk_gpui_kit::say::{Named, Reads};

impl GuideView {
    /// How wide the column with the keys is.
    const KEYS: f32 = 200.0;
    /// How much of the list fades where it goes on.
    const FADE: f32 = 20.0;

    pub(super) fn help(&self, help: &Help, look: &Look, cx: &mut Context<Self>) -> Div {
        let list = div()
            .id("shortcuts")
            .named(Role::List, t!("Shortcuts"))
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.list)
            .on_scroll_wheel(cx.listener(|_, _, _, cx| cx.notify()))
            .flex()
            .items_start()
            .gap(px(8.0))
            .children(help.columns.iter().map(|groups| {
                let groups = groups.iter().map(|group| Self::group(group, look, cx));
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(Parts::GAP))
                    .children(groups)
            }));
        let (up, down) = (
            self.list.offset().y,
            self.list.max_offset().y + self.list.offset().y,
        );
        let above = (up < px(-0.5)).then(|| Self::fade(look, 180.0).top_0());
        let below = (down > px(0.5)).then(|| Self::fade(look, 0.0).bottom_0());
        div()
            .h(px(help.height - 2.0 * PADDING))
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(18.0))
                            .text_color(look.strong)
                            .child(t!("Keyboard shortcuts")),
                    )
                    .child(Self::button(t!("Close"), Press::Close, look, cx)),
            )
            .child(
                div()
                    .pt(px(Parts::GAP))
                    .text_color(look.ink.opacity(0.6))
                    .reads(
                        "how",
                        t!(
                            "Keys separated by a space are pressed one after the other. \
                         Change them in Settings, Shortcuts."
                        ),
                    ),
            )
            .child(
                div()
                    .mt(px(8.0 + Parts::GAP))
                    .flex_1()
                    .min_h_0()
                    .relative()
                    .child(list)
                    .children(above)
                    .children(below),
            )
    }

    fn group(group: &Group, look: &Look, cx: &Context<Self>) -> Stateful<Div> {
        let rows = group.keys.iter();
        div()
            .id(group.name)
            .named(Role::Group, group.name)
            .flex_none()
            .pb(px(10.0))
            .flex()
            .flex_col()
            .gap(px(Parts::GAP))
            .child(div().text_color(look.strong).child(group.name))
            .children(rows.map(|keys| Parts::row(keys, Self::KEYS, look, cx)))
    }

    /// Shows that the list goes on past the edge at `angle`.
    fn fade(look: &Look, angle: f32) -> Div {
        div()
            .absolute()
            .left_0()
            .right_0()
            .h(px(Self::FADE))
            .bg(linear_gradient(
                angle,
                linear_color_stop(look.fill.opacity(0.0), 1.0),
                linear_color_stop(look.fill, 0.0),
            ))
    }
}
