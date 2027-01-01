//! One event, and the times it happens.

use std::collections::HashSet;

use chrono::NaiveDateTime;

use crate::{
    component::Component,
    length::Length,
    moment::Moment,
    repeat::Rule,
    zone::{Zone, Zones},
};

/// An event as its calendar has it.
#[derive(Debug)]
pub(crate) struct Event {
    pub(crate) uid: String,
    pub(crate) title: String,
    pub(crate) place: Option<String>,
    start: Moment,
    /// How long it lasts, in seconds.
    length: i64,
    rules: Vec<Rule>,
    /// Times it happens besides its rules.
    extra: Vec<Moment>,
    /// Times its rules give and it does not happen.
    except: Vec<Moment>,
    /// The time of the series this event stands in for.
    pub(crate) replaces: Option<Moment>,
    pub(crate) cancelled: bool,
}

/// How many repeats may still be worked out, so that a calendar with an
/// event every second since 1970 does not take a day to show.
pub(crate) struct Budget(pub(crate) usize);

impl Budget {
    /// Takes one of what is left.
    fn spend(&mut self) -> bool {
        let left = self.0 > 0;
        self.0 = self.0.saturating_sub(1);
        left
    }
}

impl Event {
    /// Reads `part`, unless it does not say when it starts.
    pub(crate) fn read(part: &Component, zones: &Zones) -> Option<Self> {
        let start = Moment::of(part.line("DTSTART")?, zones)?;
        let all = |name: &str| -> Vec<Moment> {
            let lines = part.lines(name);
            lines.flat_map(|line| Moment::all(line, zones)).collect()
        };
        // The end of a rule in UTC is another time on the event's own clock.
        let until = |until: &Moment| match (until, &start) {
            (
                Moment::Time { zone: Some(_), .. },
                Moment::Time {
                    zone: Some(zone), ..
                },
            ) => zone.wall(until.unix(zone)),
            _ => until.wall(),
        };
        let rules = part.lines("RRULE");
        let rules = rules.filter_map(|line| Rule::parse(&line.value, start.wall(), until));
        Some(Self {
            uid: part.text("UID").unwrap_or_default(),
            title: part.text("SUMMARY").unwrap_or_default(),
            place: part.text("LOCATION"),
            length: Self::length(part, &start, zones),
            rules: rules.collect(),
            extra: all("RDATE"),
            except: all("EXDATE"),
            replaces: all("RECURRENCE-ID").pop(),
            cancelled: part
                .line("STATUS")
                .is_some_and(|line| line.value.trim().eq_ignore_ascii_case("CANCELLED")),
            start,
        })
    }

    /// Without an end, a day lasts a day and a time lasts no time.
    fn length(part: &Component, start: &Moment, zones: &Zones) -> i64 {
        let whole = matches!(start, Moment::Day(_));
        let end = part.line("DTEND").and_then(|line| Moment::of(line, zones));
        let length = match end {
            // Days are counted on the wall: one may have 23 hours.
            Some(end) if whole => (end.wall() - start.wall()).num_seconds(),
            Some(end) => {
                let here = Zone::utc();
                end.unix(&here) - start.unix(&here)
            }
            None => {
                let length = part.line("DURATION").and_then(|l| Length::parse(&l.value));
                length.map_or(0, |length| length.0)
            }
        };
        length.max(if whole { Length::DAY } else { 0 })
    }

    /// Whether it lasts whole days.
    pub(crate) const fn whole_days(&self) -> bool {
        matches!(self.start, Moment::Day(_))
    }

    /// From when to when it happens, for a person in `here`, each time it
    /// touches `from` to `to` on their clock. It does not at the seconds
    /// since 1970 in `replaced`, where other events stand in for it.
    pub(crate) fn times(
        &self,
        (from, to): (NaiveDateTime, NaiveDateTime),
        here: &Zone,
        replaced: &HashSet<i64>,
        budget: &mut Budget,
    ) -> Vec<(NaiveDateTime, NaiveDateTime)> {
        let except: HashSet<i64> = self.except.iter().map(|time| time.unix(here)).collect();
        // Two days more, for the zone that is furthest from the person's.
        let last = Moment::shift(to, 2 * Length::DAY);
        let first = Moment::shift(from, -self.length - 2 * Length::DAY);
        let mut walls: Vec<NaiveDateTime> = Vec::new();
        for rule in &self.rules {
            let times = rule.times().take_while(|time| *time <= last);
            let times = times.take_while(|_| budget.spend());
            walls.extend(times.filter(|time| *time >= first));
        }
        let repeats = walls.into_iter().map(|wall| self.start.at(wall));
        let once = std::iter::once(self.start.clone()).filter(|_| self.rules.is_empty());
        let all = once.chain(repeats).chain(self.extra.iter().cloned());
        let mut seen = HashSet::new();
        all.filter(|time| {
            let at = time.unix(here);
            !except.contains(&at) && !replaced.contains(&at) && seen.insert(at)
        })
        .map(|time| (time.seen(0, here), time.seen(self.length, here)))
        .filter(|(start, end)| *start < to && (*end > from || *start >= from))
        .collect()
    }
}
