//! A day, or a time on one, in some time zone.

use chrono::{DateTime, NaiveDate, NaiveDateTime, NaiveTime};

use crate::{
    line::Line,
    zone::{Zone, Zones},
};

/// When something starts or ends.
#[derive(Clone, Debug)]
pub(crate) enum Moment {
    /// The start of a day, wherever the person is.
    Day(NaiveDate),
    /// A time as a clock in `zone` shows it; a clock where the person is,
    /// without one.
    Time {
        /// What the clock shows.
        wall: NaiveDateTime,
        /// Where the clock is.
        zone: Option<Zone>,
    },
}

impl Moment {
    /// The moments in `line`, which has more than one in `EXDATE` and
    /// `RDATE`. Of a period, its start.
    pub(crate) fn all(line: &Line, zones: &Zones) -> Vec<Self> {
        let zone = line.parameter("TZID").and_then(|name| zones.get(name));
        let moments = line.value.split(',');
        moments
            .filter_map(|text| Self::parse(text.split('/').next()?, zone.as_ref()))
            .collect()
    }

    /// The only moment in `line`.
    pub(crate) fn of(line: &Line, zones: &Zones) -> Option<Self> {
        Self::all(line, zones).into_iter().next()
    }

    /// Reads `20270101`, `20270101T090000` or `20270101T090000Z`.
    pub(crate) fn parse(text: &str, zone: Option<&Zone>) -> Option<Self> {
        let text = text.trim();
        if text.len() == 8 {
            let day = NaiveDate::parse_from_str(text, "%Y%m%d");
            return day.ok().map(Self::Day);
        }
        let (text, zone) = match text.strip_suffix(['Z', 'z']) {
            Some(text) => (text, Some(Zone::utc())),
            None => (text, zone.cloned()),
        };
        let wall = NaiveDateTime::parse_from_str(text, "%Y%m%dT%H%M%S").ok()?;
        Some(Self::Time { wall, zone })
    }

    /// What a clock there shows, which for a day is its first minute.
    pub(crate) fn wall(&self) -> NaiveDateTime {
        match self {
            Self::Day(day) => day.and_time(NaiveTime::MIN),
            Self::Time { wall, .. } => *wall,
        }
    }

    /// The same kind of moment when a clock there shows `wall`.
    pub(crate) fn at(&self, wall: NaiveDateTime) -> Self {
        match self {
            Self::Day(_) => Self::Day(wall.date()),
            Self::Time { zone, .. } => Self::Time {
                wall,
                zone: zone.clone(),
            },
        }
    }

    /// Seconds since 1970, for a person in `here`.
    pub(crate) fn unix(&self, here: &Zone) -> i64 {
        match self {
            Self::Day(_) => here.unix(self.wall()),
            Self::Time { wall, zone } => zone.as_ref().unwrap_or(here).unix(*wall),
        }
    }

    /// What a clock in `here` shows `after` seconds later.
    pub(crate) fn seen(&self, after: i64, here: &Zone) -> NaiveDateTime {
        match self {
            Self::Time { zone: Some(_), .. } => here.wall(self.unix(here) + after),
            // It is where the person is: no zone to go through.
            _ => Self::shift(self.wall(), after),
        }
    }

    /// `wall`, `seconds` later on the same clock.
    pub(crate) fn shift(wall: NaiveDateTime, seconds: i64) -> NaiveDateTime {
        let moved = wall.and_utc().timestamp().saturating_add(seconds);
        DateTime::from_timestamp(moved, 0).map_or(wall, |moved| moved.naive_utc())
    }
}
