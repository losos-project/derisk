//! A whole calendar, and what is on.

use std::collections::{HashMap, HashSet};

use chrono::{Days, NaiveDate, NaiveDateTime, NaiveTime};

use crate::{
    component::Component,
    event::{Budget, Event},
    zone::{Zone, Zones},
};

/// A calendar, read from an iCalendar file.
#[derive(Debug)]
pub struct Calendar {
    name: Option<String>,
    events: Vec<Event>,
}

/// An event on the days it happens, on the clock of the person.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Occurrence {
    /// What it is called, which may be empty.
    pub title: String,
    /// Where it is.
    pub place: Option<String>,
    /// Whether it takes whole days and not times of them.
    pub whole_days: bool,
    /// When it starts.
    pub start: NaiveDateTime,
    /// When it ends; after whole days, the midnight that ends the last.
    pub end: NaiveDateTime,
}

impl Occurrence {
    /// Whether any of it is on `day`.
    #[must_use]
    pub fn on(&self, day: NaiveDate) -> bool {
        let from = day.and_time(NaiveTime::MIN);
        let to = from.checked_add_days(Days::new(1)).unwrap_or(from);
        self.start < to && (self.end > from || self.start >= from)
    }
}

impl Calendar {
    /// The most repeats worked out for one question.
    const REPEATS: usize = 400_000;

    /// Reads `file`, or gives none when it is not an iCalendar file.
    #[must_use]
    pub fn read(file: &[u8]) -> Option<Self> {
        let file = Component::read(file);
        // Some files hold a calendar for each of their events.
        let calendars: Vec<_> = file.parts("VCALENDAR").collect();
        let first = calendars.first()?;
        let name = first.text("X-WR-CALNAME").or_else(|| first.text("NAME"));
        let mut zones = Zones::default();
        for calendar in &calendars {
            zones.read(calendar);
        }
        let parts = calendars
            .iter()
            .flat_map(|calendar| calendar.parts("VEVENT"));
        let parts: Vec<_> = parts.collect();
        for part in &parts {
            zones.name(part);
        }
        let events = parts.iter().filter_map(|part| Event::read(part, &zones));
        Some(Self {
            name,
            events: events.collect(),
        })
    }

    /// What it calls itself.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// What is on from the day `first` to the day `last` for a person in
    /// `here`, in order, whole days before times.
    #[must_use]
    pub fn between(&self, first: NaiveDate, last: NaiveDate, here: &Zone) -> Vec<Occurrence> {
        let from = first.and_time(NaiveTime::MIN);
        let to = last.and_time(NaiveTime::MIN);
        let to = to.checked_add_days(Days::new(1)).unwrap_or(to);
        let mut replaced: HashMap<&str, HashSet<i64>> = HashMap::new();
        for event in &self.events {
            if let Some(time) = &event.replaces {
                let times = replaced.entry(&event.uid).or_default();
                times.insert(time.unix(here));
            }
        }
        let none = HashSet::new();
        let mut budget = Budget(Self::REPEATS);
        let mut found = Vec::new();
        for event in self.events.iter().filter(|event| !event.cancelled) {
            let series = event.replaces.is_none();
            let replaced = replaced.get(event.uid.as_str()).filter(|_| series);
            let times = event.times((from, to), here, replaced.unwrap_or(&none), &mut budget);
            found.extend(times.into_iter().map(|(start, end)| Occurrence {
                title: event.title.clone(),
                place: event.place.clone(),
                whole_days: event.whole_days(),
                start,
                end,
            }));
        }
        found.sort_by_key(|on| (!on.whole_days, on.start, on.end));
        found
    }
}
