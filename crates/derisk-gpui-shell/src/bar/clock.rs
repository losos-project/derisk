//! The clock, which opens the calendar.

use gpui::{
    AnyElement, ClickEvent, Context, InteractiveElement as _, IntoElement as _, MouseButton,
    ParentElement as _, StatefulInteractiveElement as _, Styled as _, div,
    prelude::FluentBuilder as _, px,
};

use super::{Bar, look::Look, parts::flat, spots::CLOCK};

impl Bar {
    /// The date and the time, which open the calendar.
    pub(super) fn clock(&self, look: &Look, cx: &mut Context<Self>) -> AnyElement {
        let clock = match &self.content.date {
            Some(date) => format!("{date}  {}", self.content.time),
            None => self.content.time.clone(),
        };
        let marked = look.hover;
        let open = matches!(self.open, Some((CLOCK, _)));
        // Its mark is wider than its text, and moves nothing beside it.
        let mark = div()
            .absolute()
            .top(px(5.0))
            .bottom(px(5.0))
            .left(px(-4.0))
            .right(px(-4.0))
            .rounded(px(2.0))
            .when(open, |mark| mark.bg(marked))
            .group_hover("clock", move |style| style.bg(marked));
        flat("clock", clock.clone(), look)
            .group("clock")
            .relative()
            .h(px(look.height))
            .aria_expanded(open)
            .child(mark)
            .child(self.spots.track(CLOCK))
            .child(clock)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| this.open_calendar(window, cx)),
            )
            .on_click(cx.listener(|this, event: &ClickEvent, window, cx| {
                // The mouse opened it as it went down.
                if event.is_keyboard() {
                    this.open_calendar(window, cx);
                }
            }))
            .into_any_element()
    }
}
