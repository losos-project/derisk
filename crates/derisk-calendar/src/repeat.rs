//! Repeat rules, followed on the clock of the event they belong to.

use chrono::{DateTime, NaiveDateTime};
use rrule::{RRule, RRuleSet, Tz, Unvalidated};

use crate::moment::Moment;

/// One `RRULE`, and the time it starts from.
#[derive(Clone, Debug)]
pub(crate) struct Rule(RRuleSet);

impl Rule {
    /// Reads `FREQ=WEEKLY;UNTIL=…`. `until` says what the clock of the event
    /// shows when the rule ends, which is often written in UTC.
    pub(crate) fn parse(
        text: &str,
        start: NaiveDateTime,
        until: impl Fn(&Moment) -> NaiveDateTime,
    ) -> Option<Self> {
        let parts = text.trim().split(';').filter(|part| !part.is_empty());
        let parts = parts.map(|part| {
            let part = part.to_ascii_uppercase();
            let Some(end) = part.strip_prefix("UNTIL=") else {
                return part;
            };
            let end = match Moment::parse(end, None) {
                // The whole of the last day.
                Some(Moment::Day(day)) => day.and_hms_opt(23, 59, 59),
                Some(end) => Some(until(&end)),
                None => None,
            };
            end.map_or(part, |end| end.format("UNTIL=%Y%m%dT%H%M%SZ").to_string())
        });
        let rule: RRule<Unvalidated> = parts.collect::<Vec<_>>().join(";").parse().ok()?;
        // The rule is followed as if the clock were UTC's, which has no
        // daylight time to skip or repeat an hour.
        let start = start.and_utc().with_timezone(&Tz::UTC);
        let rule = rule.validate(start).ok()?;
        Some(Self(RRuleSet::new(start).rrule(rule)))
    }

    /// What the clock shows each time, without an end if the rule has none.
    pub(crate) fn times(&self) -> impl Iterator<Item = NaiveDateTime> {
        self.0
            .into_iter()
            .map(|time: DateTime<Tz>| time.naive_utc())
    }
}
