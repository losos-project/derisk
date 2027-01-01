//! When an event is on, in words.

use derisk_bar::Hours;
use derisk_calendar::{NaiveDate, NaiveDateTime, NaiveTime, Occurrence};
use derisk_words::t;

/// An event on one day, for somebody whose clock counts `hours`.
pub(super) struct When<'a> {
    pub(super) what: &'a Occurrence,
    pub(super) day: NaiveDate,
    pub(super) hours: Hours,
}

impl When<'_> {
    fn show(&self, time: NaiveDateTime) -> String {
        match self.hours {
            Hours::WholeDay => time.format("%H:%M"),
            Hours::HalfDay => time.format("%-I:%M %p"),
        }
        .to_string()
    }

    /// When it is on: `All day`, `15:00 to 16:00`, or only the
    /// end that is on `day`.
    pub(super) fn text(&self) -> String {
        let (what, day) = (self.what, self.day);
        let midnight = day.and_time(NaiveTime::MIN);
        let next = day.succ_opt().unwrap_or(day).and_time(NaiveTime::MIN);
        let starts = what.start >= midnight;
        // One that ends at midnight is over with the day.
        let ends = what.end <= next;
        match (starts, ends) {
            _ if what.whole_days => t!("All day").to_owned(),
            (true, _) if what.start == what.end => self.show(what.start),
            (true, true) => t!(
                "%{start} to %{end}",
                start = self.show(what.start),
                end = self.show(what.end)
            ),
            (true, false) => t!("From %{start}", start = self.show(what.start)),
            (false, true) => t!("Until %{end}", end = self.show(what.end)),
            (false, false) => t!("All day").to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_shows_the_part_of_an_event_that_is_on_it() {
        let at = |text: &str| text.parse::<NaiveDateTime>().unwrap();
        let day = |text: &str| text.parse::<NaiveDate>().unwrap();
        let mut event = Occurrence {
            title: String::new(),
            place: None,
            whole_days: false,
            start: at("2027-01-01T22:30:00"),
            end: at("2027-01-03T01:00:00"),
        };
        let text = |what: &Occurrence, day, hours| When { what, day, hours }.text();
        let all = ["2027-01-01", "2027-01-02", "2027-01-03"];
        let all = all.map(|on| text(&event, day(on), Hours::WholeDay));
        assert_eq!(all, ["From 22:30", "All day", "Until 01:00"]);
        event.end = at("2027-01-02T00:00:00");
        let first = day("2027-01-01");
        assert_eq!(text(&event, first, Hours::WholeDay), "22:30 to 00:00");
        assert_eq!(text(&event, first, Hours::HalfDay), "10:30 PM to 12:00 AM");
        event.end = event.start;
        assert_eq!(text(&event, first, Hours::WholeDay), "22:30");
    }
}
