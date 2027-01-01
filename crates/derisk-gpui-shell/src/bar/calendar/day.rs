//! What is on the chosen day.

use derisk_gpui_kit::{say::Named as _, tint::Tint};
use derisk_words::t;
use gpui::{
    AnyElement, App, FontWeight, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Role, Styled as _, div, px,
};
use mcsapi_components_gpui::Measure;

use super::{CalendarView, On, hours::When, names::Name};

impl CalendarView {
    /// The chosen day's name, and its events.
    pub(super) fn events(&self, cx: &App) -> Vec<AnyElement> {
        let name = Name::day(self.chosen);
        let name = div()
            .id("day")
            .named(Role::Heading, name.clone())
            .flex_none()
            .pl(Measure::space(5.0))
            .font_weight(FontWeight::SEMIBOLD)
            .child(name);
        let on = self.on.iter().filter(|on| on.what.on(self.chosen));
        let mut list: Vec<_> = on
            .enumerate()
            .map(|(index, on)| self.event(index, on, cx))
            .collect();
        if list.is_empty() {
            let none = div().id("none").named(Role::Label, t!("No events"));
            list.push(
                none.pl(Measure::space(5.0))
                    .child(t!("No events"))
                    .into_any_element(),
            );
        }
        std::iter::once(name.into_any_element())
            .chain(list)
            .collect()
    }

    /// An event: a bar in its calendar's colour, its title, when it is on,
    /// and where.
    fn event(&self, index: usize, on: &On, cx: &App) -> AnyElement {
        let when = When {
            what: &on.what,
            day: self.chosen,
            hours: self.hours,
        };
        let title = match on.what.title.as_str() {
            "" => t!("Without a title"),
            title => title,
        };
        // A place may have a line for each part of an address.
        let place = on
            .what
            .place
            .as_ref()
            .map(|place| place.replace('\n', ", "));
        let place = place.into_iter();
        let when = std::iter::once(when.text())
            .chain(place)
            .collect::<Vec<_>>();
        let when = when.join(", ");
        div()
            .id(("event", index))
            .named(Role::ListItem, format!("{title}, {when}"))
            .flex_none()
            .pl(Measure::space(5.0))
            .flex()
            .gap(Measure::space(8.0))
            .child(
                div()
                    .flex_none()
                    .w(px(3.0))
                    .rounded_full()
                    .bg(Tint::of(on.calendar, cx)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .w_full()
                            .line_clamp(2)
                            .text_ellipsis()
                            .child(title.to_owned()),
                    )
                    .child(div().w_full().line_clamp(2).text_ellipsis().child(when)),
            )
            .into_any_element()
    }
}
