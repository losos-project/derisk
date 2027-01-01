//! The calendar's buttons, and how large it is.

use std::sync::Arc;

use derisk_bar::Press;
use derisk_gpui_kit::say::Named as _;
use derisk_words::t;
use gpui::{
    AnyElement, Context, Div, InteractiveElement as _, IntoElement as _, ParentElement as _, Role,
    Stateful, StatefulInteractiveElement as _, Styled as _, div, px,
};
use mcsapi_components_gpui::Measure;

use super::CalendarView;

impl CalendarView {
    /// The space between its outline and what is in it.
    pub(super) const PAD: f32 = 12.0;
    /// The side of a day.
    pub(super) const DAY: f32 = 40.0;
    /// The height of a week.
    pub(super) const WEEK: f32 = 36.0;
    /// The height of the header, the days' names and the footer.
    pub(super) const LINE: f32 = 28.0;
    /// Room for a day's events: its name and four of them.
    const LIST: f32 = 220.0;
    /// How wide it is: seven days, the padding and the outline.
    pub(super) const WIDTH: f32 = 7.0 * Self::DAY + 2.0 * Self::PAD + 2.0;

    /// How high it wants to be, with a list of events or without one.
    pub(super) const fn height(lists: bool) -> f32 {
        let list = if lists { Self::LIST } else { 0.0 };
        3.0 * Self::LINE + 6.0 * Self::WEEK + 2.0 * Self::PAD + 2.0 + list
    }

    /// A button called `name`, without what it shows or does.
    fn button(&self, name: &'static str) -> Stateful<Div> {
        let hover = self.colours.hover;
        div()
            .id(name)
            .named(Role::Button, name)
            .tab_index(0)
            .flex_none()
            .h(px(Self::LINE - 2.0))
            .min_w(px(Self::LINE - 2.0))
            .px(Measure::space(5.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(self.colours.corners[0])
            .cursor_pointer()
            .hover(move |button| button.bg(hover))
            .focus_visible(move |button| button.bg(hover))
    }

    /// The month's name, and the way to others.
    pub(super) fn header(&self, cx: &mut Context<Self>) -> AnyElement {
        let arrow = |icon| self.glyphs.show(icon, 16.0, self.colours.ink);
        let today = self.button(t!("Today")).child(t!("Today"));
        let before = self
            .button(t!("Previous month"))
            .child(arrow("go-previous"));
        let after = self.button(t!("Next month")).child(arrow("go-next"));
        div()
            .flex_none()
            .h(px(Self::LINE))
            .flex()
            .items_center()
            .gap(Measure::space(4.0))
            .child(self.title())
            .child(today.on_click(cx.listener(|this, _, _, cx| this.choose(this.today, cx))))
            .child(before.on_click(cx.listener(|this, _, _, cx| this.turn(-1, cx))))
            .child(after.on_click(cx.listener(|this, _, _, cx| this.turn(1, cx))))
            .into_any_element()
    }

    /// The way to Settings, where calendars are added and removed.
    pub(super) fn footer(&self, cx: &mut Context<Self>) -> AnyElement {
        let name = if self.lists {
            t!("Calendars")
        } else {
            t!("Add calendar")
        };
        let button = self.button(name).child(name);
        let button = button.on_click(cx.listener(|this, _, window, _| {
            let link = Arc::clone(&this.link);
            std::thread::spawn(move || link.press(&Press::Calendars));
            window.remove_window();
        }));
        div()
            .flex_none()
            .h(px(Self::LINE))
            .flex()
            .items_end()
            .child(button)
            .into_any_element()
    }
}
