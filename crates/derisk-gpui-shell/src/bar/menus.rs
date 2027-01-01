//! The focused window's menus in the middle of the bar, or half of them on
//! each side of the display's notch. They show while the pointer is on the
//! bar, one of them is open, or the keys walk the bar.

use std::ops::Range;

use gpui::{
    AnyElement, ClickEvent, Context, InteractiveElement as _, IntoElement, MouseButton,
    MouseDownEvent, ParentElement, Role, SharedString, StatefulInteractiveElement as _, Styled,
    Window, div, prelude::FluentBuilder as _, px, relative,
};
use mcsapi_components_gpui::ScrollArea;

use super::{Bar, look::Look};
use derisk_gpui_kit::say::Named;

impl Bar {
    /// The least part that a window's title has of the bar without menus, or
    /// of what is left of a notch.
    const LEFT: f32 = 0.4;
    /// The least part of the bar that it has beside the menus.
    const SIDE: f32 = 0.25;
    /// The most of it that the status takes from the menus.
    const STATUS: f32 = 0.5;
    /// The room between two menus, and around them.
    const APART: f32 = 24.0;

    /// The pointer came onto the bar, or left it.
    pub(super) fn point(&mut self, on: bool, cx: &mut Context<Self>) {
        if self.pointed != on {
            self.pointed = on;
            cx.notify();
        }
    }

    /// Which of `count` menus are left of a `notch` this wide and which are
    /// right of it; all are in the first range without one.
    fn halves(count: usize, notch: f32) -> [Range<usize>; 2] {
        let left = if notch > 0.0 { count / 2 } else { count };
        [0..left, left..count]
    }

    /// Follows the keys through the menus.
    pub(super) fn follow_halves(&mut self, window: &Window, cx: &Context<Self>) {
        let halves = Self::halves(self.content.menus.len(), self.content.room.notch());
        for (stops, half) in self.menus.iter_mut().zip(halves) {
            stops.follow(half.len(), window, cx);
        }
    }

    /// What is on the bar, left to right.
    pub(super) fn row(
        &self,
        look: &Look,
        width: f32,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let keys = window.last_input_was_keyboard() && window.focused(cx).is_some();
        let shown = self.pointed || self.open.is_some() || keys;
        let side = || div().flex_1().h_full().flex().items_center();
        let (title, status) = (self.left(look, width, cx), self.right(look, cx));
        if self.content.room.notch() > 0.0 {
            // Both sides are as wide, whatever they hold: that is where the
            // notch is.
            let [before, after] = [0, 1].map(|half| self.titles(half, shown, look, cx));
            return vec![
                side()
                    .min_w_0()
                    .child(side().min_w(relative(Self::LEFT)).child(title))
                    .child(before)
                    .into_any_element(),
                div()
                    .flex_none()
                    .w(px(self.content.room.notch()))
                    .into_any_element(),
                side()
                    .min_w_0()
                    .justify_between()
                    .child(after)
                    .child(status)
                    .into_any_element(),
            ];
        }
        // Without menus the status may have all that the title leaves.
        if self.content.menus.is_empty() {
            let focused = self.content.focused.is_some();
            let left = side().when(focused, |left| left.min_w(relative(Self::LEFT)));
            return vec![left.child(title).into_any_element(), status];
        }
        vec![
            side()
                .min_w(relative(Self::SIDE))
                .child(title)
                .into_any_element(),
            self.titles(0, shown, look, cx),
            side()
                .max_w(relative(Self::STATUS))
                .justify_end()
                .child(status)
                .into_any_element(),
        ]
    }

    /// The menus of one half, which are there and are not seen while not
    /// `shown`: a screen reader and the keys find them all the same.
    fn titles(&self, half: usize, shown: bool, look: &Look, cx: &mut Context<Self>) -> AnyElement {
        let stops = &self.menus[half];
        let [left, right] = Self::halves(self.content.menus.len(), self.content.room.notch());
        let titles = if half == 0 { left } else { right }.enumerate();
        let titles = titles.filter_map(|(place, index)| {
            let entry = self.entry(index, look, cx)?;
            Some(stops.hold(place, entry))
        });
        let name = ["menus", "menus-after"][half];
        div()
            .min_w_0()
            .px(px(Self::APART / 2.0))
            .opacity(if shown { 1.0 } else { 0.0 })
            .child(
                ScrollArea::across(name)
                    .track(&stops.list)
                    .bar_outside(Look::BAR)
                    .h(px(look.height))
                    .items_center()
                    .gap(px(Self::APART))
                    .children(titles.collect::<Vec<_>>()),
            )
            .into_any_element()
    }

    /// The title of menu `index`, which opens it.
    fn entry(&self, index: usize, look: &Look, cx: &mut Context<Self>) -> Option<AnyElement> {
        let window = self.content.focused.as_ref()?.window;
        let menu = self.content.menus.get(index)?;
        let (pressed, keyed) = (menu.clone(), menu.clone());
        let marked = look.hover;
        let open = matches!(self.open, Some((spot, _)) if spot == index);
        let title = div()
            .id(SharedString::from(format!("menu-{index}")))
            .named(Role::MenuItem, menu.title.clone())
            .flex_none()
            .relative()
            .h(px(18.0))
            .px(px(4.0))
            .flex()
            .items_center()
            .rounded(px(2.0))
            .when(open, |title| title.bg(marked))
            .aria_expanded(open)
            .cursor_pointer()
            .tab_index(0)
            .focus_visible(move |style| style.bg(marked))
            .hover(move |style| style.bg(marked))
            .child(self.spots.track(index))
            .child(menu.title.clone())
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _: &MouseDownEvent, window_, cx| {
                    let at = this.spots.bounds(index);
                    this.open_own(window, (index, &pressed), at, window_, cx);
                }),
            )
            .on_click(cx.listener(move |this, event: &ClickEvent, window_, cx| {
                // The mouse opened it as it went down.
                if event.is_keyboard() {
                    let at = this.spots.bounds(index);
                    this.open_own(window, (index, &keyed), at, window_, cx);
                }
            }));
        Some(title.into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use super::Bar;

    #[test]
    fn a_notch_has_half_of_the_menus_on_each_side() {
        assert_eq!(Bar::halves(6, 185.0), [0..3, 3..6]);
        // The title is on the left, so the odd one is on the right.
        assert_eq!(Bar::halves(5, 185.0), [0..2, 2..5]);
        assert_eq!(Bar::halves(5, 0.0), [0..5, 5..5]);
        assert_eq!(Bar::halves(0, 185.0), [0..0, 0..0]);
    }
}
