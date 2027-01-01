//! Adding a calendar: the field, its button, and what they do.

use derisk_calendar::{Problem, Shelf, Source};
use derisk_words::t;
use gpui::{
    AnyElement, Context, Entity, Focusable as _, IntoElement, ParentElement, Styled, Subscription,
    div,
};
use mcsapi_components_gpui::{Button, ButtonSize, Input, Measure, TextInput};

use crate::{SettingsWindow, field::Field};

impl SettingsWindow {
    /// Opens the page with `text`, a link or a file, ready to be added.
    pub(crate) fn offer_calendar(&mut self, text: &str, cx: &mut Context<Self>) {
        self.app.page = derisk_settings::Page::Calendars;
        self.type_into(Field::NewCalendar, text.to_owned(), cx);
    }

    /// The field for a link or a file, and the button that adds it.
    pub(super) fn calendar_adder(&mut self, cx: &mut Context<Self>) -> AnyElement {
        // The button and the gap beside the field.
        const ADD: f32 = 62.0;
        let input = self.field(Field::NewCalendar, cx);
        if self.calendars.enter.is_none() {
            self.calendars.enter = Some(Self::add_on_enter(&input, cx));
        }
        let width = if self.phone { 180.0 } else { 400.0 };
        let add = Button::new(t!("Add"))
            .id("calendar-add")
            .size(ButtonSize::Sm)
            .enabled(!self.calendars.adding)
            .on_click(cx.listener(|this, _, _, cx| this.add_calendar(cx)));
        div()
            .flex()
            .items_center()
            .gap(Measure::space(8.0))
            .child(Input::new(&input).width(self.room.fit(width + ADD) - ADD))
            .child(add)
            .into_any_element()
    }

    /// Adds what is typed on Enter. `input` binds Enter itself, so the key
    /// is caught before GPUI looks for what is bound to it.
    fn add_on_enter(input: &Entity<TextInput>, cx: &mut Context<Self>) -> Subscription {
        let this = cx.weak_entity();
        let input = input.clone();
        cx.intercept_keystrokes(move |event, window, cx| {
            let stroke = &event.keystroke;
            let enter = stroke.key == "enter" && !stroke.modifiers.modified();
            if !enter || !input.read(cx).focus_handle(cx).is_focused(window) {
                return;
            }
            let _ = this.update(cx, |this, cx| {
                if !this.calendars.adding {
                    this.add_calendar(cx);
                }
            });
            cx.stop_propagation();
        })
    }

    /// Fetches what is typed and adds it, or says why not.
    fn add_calendar(&mut self, cx: &mut Context<Self>) {
        let typed = self.typed(Field::NewCalendar, cx);
        self.calendars.adding = true;
        self.calendars.problem = None;
        cx.notify();
        let add = cx.background_executor().spawn(async move {
            let source = Source::parse(&typed)?;
            Shelf::own().ok_or(Problem::Unknown)?.add(source)
        });
        cx.spawn(async move |this, cx| {
            let added = add.await;
            let _ = this.update(cx, |this, cx| {
                this.calendars.adding = false;
                match added {
                    Ok(_) => this.type_into(Field::NewCalendar, String::new(), cx),
                    Err(problem) => this.calendars.problem = Some(problem.to_string()),
                }
                this.calendars.list();
                cx.notify();
            });
        })
        .detach();
    }
}
