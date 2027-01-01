//! The months and the days of the week, in words.

use derisk_calendar::{Datelike as _, NaiveDate};
use derisk_nearest::Nearest as _;
use derisk_words::{Words, mark, t};

/// A date in words.
pub(super) struct Name;

impl Name {
    const MONTHS: [&str; 12] = [
        mark!("January"),
        mark!("February"),
        mark!("March"),
        mark!("April"),
        mark!("May"),
        mark!("June"),
        mark!("July"),
        mark!("August"),
        mark!("September"),
        mark!("October"),
        mark!("November"),
        mark!("December"),
    ];
    const DAYS: [&str; 7] = [
        mark!("Monday"),
        mark!("Tuesday"),
        mark!("Wednesday"),
        mark!("Thursday"),
        mark!("Friday"),
        mark!("Saturday"),
        mark!("Sunday"),
    ];
    /// What is over the days' columns.
    const SHORT: [&str; 7] = [
        mark!("Mo"),
        mark!("Tu"),
        mark!("We"),
        mark!("Th"),
        mark!("Fr"),
        mark!("Sa"),
        mark!("Su"),
    ];

    fn of<const N: usize>(names: [&'static str; N], index: u32) -> &'static str {
        let index: usize = index.nearest();
        Words::of(names.get(index).copied().unwrap_or_default())
    }

    /// The days over their columns, from Monday.
    pub(super) fn columns() -> [&'static str; 7] {
        Self::SHORT.map(Words::of)
    }

    /// `January 2027`.
    pub(super) fn month(day: NaiveDate) -> String {
        let month = Self::of(Self::MONTHS, day.month0());
        t!("%{month} %{year}", month, year = day.year())
    }

    /// `Friday 1 January`.
    pub(super) fn day(day: NaiveDate) -> String {
        let weekday = Self::of(Self::DAYS, day.weekday().num_days_from_monday());
        let month = Self::of(Self::MONTHS, day.month0());
        t!(
            "%{weekday} %{day} %{month}",
            weekday,
            day = day.day(),
            month
        )
    }
}
