//! The calendar date and wall-clock time.

use derisk_words::{Words, mark};
use serde::{Deserialize, Serialize};

use crate::utc_offset;

/// A calendar date and wall-clock time.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Clock {
    /// Year, e.g. 2026.
    pub year: i32,
    /// Month, 1–12.
    pub month: u8,
    /// Day of month, 1–31.
    pub day: u8,
    /// Hour, 0–23.
    pub hour: u8,
    /// Minute, 0–59.
    pub minute: u8,
    /// Day of week, 0 = Monday.
    pub weekday: u8,
}

const WEEKDAYS: [&str; 7] = [
    mark!("Mon"),
    mark!("Tue"),
    mark!("Wed"),
    mark!("Thu"),
    mark!("Fri"),
    mark!("Sat"),
    mark!("Sun"),
];
const MONTHS: [&str; 12] = [
    mark!("Jan"),
    mark!("Feb"),
    mark!("Mar"),
    mark!("Apr"),
    mark!("May"),
    mark!("Jun"),
    mark!("Jul"),
    mark!("Aug"),
    mark!("Sep"),
    mark!("Oct"),
    mark!("Nov"),
    mark!("Dec"),
];

impl Clock {
    /// Converts Unix seconds plus a UTC offset into civil time.
    #[must_use]
    pub fn from_unix(seconds: i64, utc_offset: i64) -> Self {
        let local = seconds + utc_offset;
        let days = local.div_euclid(86_400);
        let secs = local.rem_euclid(86_400);
        // Howard Hinnant's civil_from_days.
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = doy - (153 * mp + 2) / 5 + 1;
        let month = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = yoe + era * 400 + i64::from(month <= 2);
        Self {
            year: i32::try_from(year).unwrap_or(i32::MAX),
            month: small(month),
            day: small(day),
            hour: small(secs / 3600),
            minute: small(secs % 3600 / 60),
            // 1970-01-01 was a Thursday.
            weekday: small((days + 3).rem_euclid(7)),
        }
    }

    /// The current UTC time from the system clock.
    #[must_use]
    pub fn now_utc() -> Self {
        Self::from_unix(unix_now(), 0)
    }

    /// The current wall-clock time in the machine's time zone, the one
    /// first-boot setup and `timedatectl set-timezone` point /etc/localtime
    /// at. The file is read on every call, so a new zone shows at the next
    /// tick; with no readable zone file the clock stays on UTC.
    #[must_use]
    pub fn now_local() -> Self {
        let secs = unix_now();
        let offset = std::fs::read("/etc/localtime")
            .ok()
            .and_then(|tzif| utc_offset(&tzif, secs))
            .unwrap_or(0);
        Self::from_unix(secs, offset)
    }

    /// `HH:MM`.
    #[must_use]
    pub fn time_label(&self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }

    /// e.g. `3:07 PM`.
    #[must_use]
    pub fn time_label_12h(&self) -> String {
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
        small((i64::from(self.weekday) - (i64::from(self.day) - 1)).rem_euclid(7))
    }
}

/// A part of a date other than its year, all of which fit in a byte.
fn small(part: i64) -> u8 {
    u8::try_from(part).unwrap_or_default()
}

fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}
