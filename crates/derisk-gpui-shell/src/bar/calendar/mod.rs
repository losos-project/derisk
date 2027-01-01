//! The calendar that opens from the clock: a month, and what is on the
//! chosen day in the person's calendars.

mod agenda;
mod day;
mod hours;
mod keys;
mod month;
mod names;
mod open;
mod parts;

use std::sync::Arc;

use derisk_bar::Hours;
use derisk_calendar::{Datelike as _, Months, NaiveDate};
use derisk_gpui_kit::{glyph::Glyphs, say::Named as _};
use gpui::{
    Context, FocusHandle, InteractiveElement as _, IntoElement, ParentElement as _, Render, Role,
    Styled as _, Subscription, Window, div, prelude::FluentBuilder as _, px,
};
use mcsapi_components_gpui::{Measure, ScrollArea};

use super::{look::Look, menu::look::MenuLook, wire::Wire};
use agenda::{Agenda, On};

/// The popup's root.
pub(super) struct CalendarView {
    link: Arc<dyn Wire>,
    look: Look,
    colours: MenuLook,
    glyphs: Glyphs,
    hours: Hours,
    today: NaiveDate,
    /// The day whose events are listed; its month is the one that shows.
    chosen: NaiveDate,
    agenda: Arc<Agenda>,
    /// What is on in that month.
    on: Vec<On>,
    /// Whether the person has calendars, and so the popup room for a list.
    lists: bool,
    /// The days, which the arrows walk.
    days: FocusHandle,
    _keys: Subscription,
}

impl CalendarView {
    /// The first and the last day of the month that shows.
    fn month(&self) -> (NaiveDate, NaiveDate) {
        let first = self.chosen.with_day(1).unwrap_or(self.chosen);
        let next = first.checked_add_months(Months::new(1));
        let last = next.and_then(|next| next.pred_opt());
        (first, last.unwrap_or(first))
    }

    /// Lists what is on `day`, in its month.
    fn choose(&mut self, day: NaiveDate, cx: &mut Context<Self>) {
        let month = |day: NaiveDate| (day.year(), day.month0());
        let turned = month(self.chosen) != month(day);
        self.chosen = day;
        if turned {
            self.on.clear();
            self.look_up(cx);
        }
        cx.notify();
    }

    /// Shows the month before or after.
    fn turn(&mut self, months: i32, cx: &mut Context<Self>) {
        let by = Months::new(months.unsigned_abs());
        let day = if months < 0 {
            self.chosen.checked_sub_months(by)
        } else {
            self.chosen.checked_add_months(by)
        };
        if let Some(day) = day {
            self.choose(day, cx);
        }
    }

    /// Reads the calendars, and again once those that are old were fetched.
    fn read(cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                let read = cx.background_executor().spawn(async { Agenda::read() });
                let agenda = Arc::new(read.await);
                let shown = this.update(cx, |this, cx| {
                    this.agenda = agenda;
                    this.look_up(cx);
                });
                let refresh = async { Agenda::refresh() };
                if shown.is_err() || !cx.background_executor().spawn(refresh).await {
                    return;
                }
            }
        })
        .detach();
    }

    /// Looks up what is on in the month that shows.
    fn look_up(&self, cx: &mut Context<Self>) {
        let (first, last) = self.month();
        let agenda = Arc::clone(&self.agenda);
        cx.spawn(async move |this, cx| {
            let on = async move { agenda.between(first, last) };
            let on = cx.background_executor().spawn(on).await;
            let _ = this.update(cx, |this, cx| {
                // The person may have gone on to another month.
                if this.month().0 == first {
                    this.on = on;
                    cx.notify();
                }
            });
        })
        .detach();
    }
}

impl Render for CalendarView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colours = self.colours;
        div()
            .id("calendar")
            .named(Role::Dialog, "Calendar")
            .size_full()
            .p(px(Self::PAD))
            .bg(colours.fill)
            .text_color(colours.ink)
            .font_family(self.look.font.clone())
            .text_size(px(self.look.size))
            .border_1()
            .border_color(colours.line)
            .rounded(colours.corners[1])
            .flex()
            .flex_col()
            .child(self.header(cx))
            .child(self.weeks(cx))
            .when(self.lists, |calendar| {
                let list = ScrollArea::down("events").bar_outside(Self::PAD / 2.0);
                let list = list.gap(Measure::space(8.0)).children(self.events(cx));
                let list = div().flex_1().min_h_0().py(Measure::space(8.0)).child(list);
                calendar.child(list)
            })
            .child(self.footer(cx))
    }
}
