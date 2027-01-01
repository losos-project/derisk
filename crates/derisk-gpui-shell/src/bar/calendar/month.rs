//! The month: a week to a row, from Monday.

use derisk_calendar::{Datelike as _, NaiveDate};
use derisk_gpui_kit::{say::Named as _, tint::Tint};
use derisk_nearest::Nearest as _;
use derisk_words::t;
use gpui::{
    AnyElement, Context, FontWeight, Hsla, InteractiveElement as _, IntoElement as _,
    ParentElement as _, Role, StatefulInteractiveElement as _, Styled as _, div,
    prelude::FluentBuilder as _, px,
};
use mcsapi_components_gpui::Measure;

use super::{CalendarView, names::Name};

impl CalendarView {
    /// The most calendars that mark a day.
    const MARKS: usize = 4;

    /// The name of the month that shows.
    pub(super) fn title(&self) -> AnyElement {
        div()
            .id("month")
            .role(Role::Heading)
            .aria_label(Name::month(self.chosen))
            .flex_1()
            .pl(Measure::space(5.0))
            .font_weight(FontWeight::SEMIBOLD)
            .child(Name::month(self.chosen))
            .into_any_element()
    }

    /// The names of the days, and the days under them.
    pub(super) fn weeks(&self, cx: &mut Context<Self>) -> AnyElement {
        let names = Name::columns().map(|name| {
            div()
                .w(px(Self::DAY))
                .h(px(Self::LINE))
                .flex()
                .items_center()
                .justify_center()
                .child(name)
        });
        let (first, last) = self.month();
        let before: usize = first.weekday().num_days_from_monday().nearest();
        let blanks =
            (0..before).map(|_| div().w(px(Self::DAY)).h(px(Self::WEEK)).into_any_element());
        let days = first.iter_days().take_while(|day| *day <= last);
        let days = days.map(|day| self.day(day, cx)).collect::<Vec<_>>();
        div()
            .id("days")
            .named(Role::Grid, Name::month(self.chosen))
            .track_focus(&self.days)
            .tab_index(0)
            .flex_none()
            .w(px(7.0 * Self::DAY))
            .h(px(Self::LINE + 6.0 * Self::WEEK))
            .flex()
            .flex_wrap()
            .content_start()
            .children(names)
            .children(blanks)
            .children(days)
            .into_any_element()
    }

    /// One day: its number, and a dot for each calendar with something on.
    fn day(&self, day: NaiveDate, cx: &mut Context<Self>) -> AnyElement {
        let colours = self.colours;
        let on = self.on.iter().filter(|on| on.what.on(day));
        let mut calendars: Vec<usize> = on.clone().map(|on| on.calendar).collect();
        calendars.sort_unstable();
        calendars.dedup();
        let name = match on.count() {
            0 => Name::day(day),
            1 => t!("%{day}, 1 event", day = Name::day(day)),
            count => t!("%{day}, %{count} events", day = Name::day(day), count),
        };
        let today = day == self.today;
        let ink = if today {
            self.look.on_accent()
        } else {
            colours.ink
        };
        let dot = |colour: Hsla| div().size(px(4.0)).rounded_full().bg(colour);
        let dots = calendars.into_iter().take(Self::MARKS);
        // On today's fill a dot in the accent would not show.
        let dots = dots.map(|calendar| dot(if today { ink } else { Tint::of(calendar, cx) }));
        let dots: Vec<_> = dots.collect();
        let chosen = day == self.chosen;
        let accent = self.look.accent;
        let number = div()
            .size(px(Self::WEEK - 4.0))
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .rounded(colours.corners[0])
            .border_1()
            .border_color(if chosen {
                accent
            } else {
                gpui::transparent_black()
            })
            .text_color(ink)
            .when(today, |number| number.bg(accent))
            .when(chosen && today, |number| number.border_color(colours.ink))
            .when(!today, |number| {
                number.hover(move |number| number.bg(colours.hover))
            })
            .child(day.day().to_string())
            .child(
                div()
                    .absolute()
                    .bottom(px(3.0))
                    .w_full()
                    .flex()
                    .justify_center()
                    .gap(px(2.0))
                    .children(dots),
            );
        div()
            .id(("day", day.day()))
            .named(Role::GridCell, name)
            .aria_selected(chosen)
            .w(px(Self::DAY))
            .h(px(Self::WEEK))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .child(number)
            .on_click(cx.listener(move |this, _, _, cx| this.choose(day, cx)))
            .into_any_element()
    }
}
