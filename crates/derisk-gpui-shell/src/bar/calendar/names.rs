//! The months and the days of the week, in words.

use derisk_calendar::{Datelike as _, NaiveDate};
use derisk_nearest::Nearest as _;

/// A date in words.
pub(super) struct Name;

impl Name {
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    const DAYS: [&str; 7] = [
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
        "Sunday",
    ];
    /// The days over their columns, from Monday.
    pub(super) const SHORT: [&str; 7] = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];

    fn of<const N: usize>(names: [&'static str; N], index: u32) -> &'static str {
        let index: usize = index.nearest();
        names.get(index).copied().unwrap_or_default()
    }

    /// `January 2027`.
    pub(super) fn month(day: NaiveDate) -> String {
        format!("{} {}", Self::of(Self::MONTHS, day.month0()), day.year())
    }

    /// `Friday 1 January`.
    pub(super) fn day(day: NaiveDate) -> String {
        let week = Self::of(Self::DAYS, day.weekday().num_days_from_monday());
        let month = Self::of(Self::MONTHS, day.month0());
        format!("{week} {} {month}", day.day())
    }
}
