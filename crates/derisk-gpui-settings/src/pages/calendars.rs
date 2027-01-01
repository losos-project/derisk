//! The Calendars page: the iCal files and links whose events the top bar's
//! calendar shows. What is changed here is kept at once.

use derisk_calendar::{Entry, Shelf};
use derisk_gpui_kit::{frame::Frame, tint::Tint};
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, Subscription, div, px};
use mcsapi_components_gpui::{Button, ButtonSize, ButtonVariant, Measure, Switch};

use crate::SettingsWindow;

mod add;

/// What the page knows of the person's calendars.
#[derive(Default)]
pub struct Calendars {
    /// Each, and why it could not be read again.
    list: Vec<(Entry, Option<String>)>,
    /// Whether the list was read.
    read: bool,
    /// Whether one is being fetched.
    adding: bool,
    /// Why the last one was not added, or the list not kept.
    problem: Option<String>,
    /// Adds what is typed on Enter.
    enter: Option<Subscription>,
}

impl Calendars {
    /// Reads the list, keeping what is known of each calendar.
    fn list(&mut self) {
        let entries = Shelf::own().map(|shelf| shelf.entries());
        let known = std::mem::take(&mut self.list);
        let same = |entry: &Entry| known.iter().find(|(old, _)| old.source == entry.source);
        let entries = entries.unwrap_or_default().into_iter();
        let entries = entries.map(|entry| {
            let problem = same(&entry).and_then(|(_, problem)| problem.clone());
            (entry, problem)
        });
        self.list = entries.collect();
        self.read = true;
    }

    /// Does `change` to the list on disk, and reads it again.
    fn change(&mut self, change: impl FnOnce(&Shelf) -> std::io::Result<()>) {
        let changed = Shelf::own().map_or(Ok(()), |shelf| change(&shelf));
        self.problem = changed.err().map(|error| error.to_string());
        self.list();
    }
}

impl SettingsWindow {
    pub(super) fn calendars(&mut self, cx: &mut Context<Self>) -> AnyElement {
        if !self.calendars.read {
            self.calendars.list();
            self.refresh_calendars(cx);
        }
        let list = self.calendars.list.clone();
        let list = list.iter().enumerate();
        let mut parts: Vec<_> = list
            .map(|(index, (entry, problem))| Self::calendar(index, entry, problem.as_deref(), cx))
            .collect();
        parts.push(self.calendar_adder(cx));
        if self.calendars.adding {
            parts.push(
                self.working(t!("Adding the calendar…"), cx)
                    .into_any_element(),
            );
        } else {
            self.idle();
        }
        if let Some(problem) = self.calendars.problem.clone() {
            parts.push(Self::failure(cx, problem).into_any_element());
        }
        Self::section(parts).into_any_element()
    }

    /// A calendar: its colour, whether it shows, and folded, its removal.
    fn calendar(
        index: usize,
        entry: &Entry,
        problem: Option<&str>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (shown, removed) = (entry.clone(), entry.clone());
        let show = Switch::new(("calendar", index), entry.shown)
            .name(entry.name.clone())
            .on_change(cx.listener(move |this, on: &bool, _, cx| {
                this.calendars.change(|shelf| shelf.show(&shown, *on));
                cx.notify();
            }));
        let remove = Button::new(t!("Remove"))
            .id(("calendar-remove", index))
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.calendars.change(|shelf| shelf.remove(&removed));
                cx.notify();
            }));
        let colour = div().flex_none().size(px(10.0)).rounded_full();
        // Named after it: what follows one that goes stays folded.
        let id = format!("{:?}", entry.source);
        let line = Frame::actions(id, entry.name.clone(), [remove]);
        let line = div()
            .w_full()
            .flex()
            .items_start()
            .gap(Measure::space(8.0))
            .child(colour.mt(Measure::space(17.0)).bg(Tint::of(index, cx)))
            .child(div().flex_none().mt(Measure::space(12.0)).child(show))
            .child(div().flex_1().min_w_0().child(line));
        let problem = problem.map(|problem| Self::failure(cx, problem.to_owned()));
        div().child(line).children(problem).into_any_element()
    }

    /// Reads the calendars that are old again, to say which cannot be.
    fn refresh_calendars(&self, cx: &mut Context<Self>) {
        for (entry, _) in self.calendars.list.clone() {
            let asked = entry.clone();
            let refresh = cx.background_executor().spawn(async move {
                let refreshed = Shelf::own()?.refresh(&asked);
                refreshed.err().map(|problem| problem.to_string())
            });
            cx.spawn(async move |this, cx| {
                let problem = refresh.await;
                let _ = this.update(cx, |this, cx| {
                    let mut list = this.calendars.list.iter_mut();
                    if let Some(known) = list.find(|(known, _)| known.source == entry.source) {
                        known.1 = problem;
                        cx.notify();
                    }
                });
            })
            .detach();
        }
    }
}
