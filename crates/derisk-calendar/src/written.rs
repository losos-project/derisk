//! A time zone as a calendar describes it (`VTIMEZONE`).

use crate::{component::Component, length::Length, moment::Moment, repeat::Rule};

/// When the clocks of a zone change, and to what.
#[derive(Debug)]
pub(crate) struct Written {
    /// The offset before the first change.
    first: i64,
    /// Each change since, in order: when, and the offset from then on.
    changes: Vec<(i64, i64)>,
}

impl Written {
    /// As many changes as a rule is followed for: twice a year from 1601,
    /// where Outlook starts its rules, to past 2200.
    const MOST: usize = 620;

    /// Reads the zone in `part`.
    pub(crate) fn read(part: &Component) -> Option<Self> {
        let mut changes = Vec::new();
        for period in part.inside() {
            let offset = |name| Self::parse(&period.line(name)?.value);
            let (Some(from), Some(to)) = (offset("TZOFFSETFROM"), offset("TZOFFSETTO")) else {
                continue;
            };
            let Some(start) = period.line("DTSTART") else {
                continue;
            };
            let Some(start) = Moment::parse(&start.value, None) else {
                continue;
            };
            // A change is given in the time it changes from.
            let mut add = |at: &Moment| {
                let at = at.wall().and_utc().timestamp() - from;
                changes.push((at, from, to));
            };
            add(&start);
            for line in period.lines("RDATE") {
                let days = line.value.split(',');
                let days = days.filter_map(|day| Moment::parse(day, None));
                days.for_each(|day| add(&day));
            }
            for line in period.lines("RRULE") {
                // Here the end of a rule is UTC, or the zone's own time.
                let until = |until: &Moment| match until {
                    Moment::Time { zone: Some(_), .. } => Moment::shift(until.wall(), from),
                    _ => until.wall(),
                };
                if let Some(rule) = Rule::parse(&line.value, start.wall(), until) {
                    let times = rule.times().take(Self::MOST);
                    times.for_each(|wall| add(&start.at(wall)));
                }
            }
        }
        changes.sort_unstable();
        changes.dedup();
        let first = changes.first()?.1;
        let changes = changes.into_iter().map(|(at, _, to)| (at, to));
        Some(Self {
            first,
            changes: changes.collect(),
        })
    }

    /// Seconds east of UTC at `unix`.
    pub(crate) fn offset(&self, unix: i64) -> i64 {
        let past = self.changes.partition_point(|(at, _)| *at <= unix);
        let last = past.checked_sub(1).and_then(|at| self.changes.get(at));
        last.map_or(self.first, |(_, offset)| *offset)
    }

    /// Reads `+0100`, `-0330` or `+013045`.
    fn parse(text: &str) -> Option<i64> {
        let text = text.trim();
        let (sign, digits) = match text.strip_prefix('-') {
            Some(digits) => (-1, digits),
            None => (1, text.trim_start_matches('+')),
        };
        if !digits.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        let part = |at: usize| digits.get(at..at + 2)?.parse::<i64>().ok();
        let seconds = part(0)? * Length::HOUR + part(2)? * 60 + part(4).unwrap_or(0);
        Some(sign * seconds)
    }
}
