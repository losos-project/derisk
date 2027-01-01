//! The clock a view holds, and how a card words it.

use crate::{Clock, Words};

const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

impl Clock {
    /// Noon on Saturday 1 January 2000, what derisk shows a plugin that may
    /// not see the clock.
    pub(crate) fn untold() -> Self {
        Self {
            year: 2000,
            month: 1,
            day: 1,
            hour: 12,
            minute: 0,
            weekday: 5,
            twenty_four_hour: true,
        }
    }

    /// `HH:MM` on a 24-hour clock, e.g. `3:07 PM` on a 12-hour one.
    #[must_use]
    pub fn time_label(&self) -> String {
        if self.twenty_four_hour {
            return format!("{:02}:{:02}", self.hour, self.minute);
        }
        let hour = match self.hour % 12 {
            0 => 12,
            h => h,
        };
        let half = if self.hour < 12 { "AM" } else { "PM" };
        format!("{hour}:{:02} {half}", self.minute)
    }

    /// e.g. `Sat 3 Oct`.
    #[must_use]
    pub fn date_label(&self) -> String {
        format!(
            "{} {} {}",
            Words::of(WEEKDAYS[usize::from(self.weekday % 7)]),
            self.day,
            Words::of(MONTHS[usize::from(self.month.clamp(1, 12) - 1)])
        )
    }

    /// Number of days in this clock's month.
    #[must_use]
    pub fn days_in_month(&self) -> u8 {
        match self.month {
            2 if (self.year % 4 == 0 && self.year % 100 != 0) || self.year % 400 == 0 => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        }
    }

    /// Weekday (0 = Monday) of the first day of this clock's month.
    #[must_use]
    pub fn first_weekday(&self) -> u8 {
        let first = (i32::from(self.weekday) - (i32::from(self.day) - 1)).rem_euclid(7);
        u8::try_from(first).unwrap_or(0)
    }
}
