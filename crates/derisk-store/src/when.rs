//! When something happened, the way a person says it.

use derisk_words::{Words, mark, t};

/// Times in seconds since 1970.
#[derive(Debug)]
pub struct When;

impl When {
    /// Seconds since 1970, now.
    #[must_use]
    pub fn now() -> i64 {
        derisk_sys::time::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
    }

    /// How long ago `then` was, the way a person says it.
    #[must_use]
    pub fn ago(now: i64, then: i64) -> String {
        let days = (now - then).div_euclid(86_400);
        match days {
            ..=0 => "today".into(),
            1 => "yesterday".into(),
            2..=13 => t!("%{days} days ago", days),
            14..=59 => t!("%{days} weeks ago", days = days / 7),
            _ => Self::date(then),
        }
    }

    /// A day as `17 October 2026`, in UTC, which is what AppStream dates are.
    #[must_use]
    pub fn date(timestamp: i64) -> String {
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
        // Howard Hinnant's civil_from_days.
        let z = timestamp.div_euclid(86_400) + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = doy - (153 * mp + 2) / 5 + 1;
        // `mp` counts from March; the year it counts in ends in February.
        let month = usize::try_from(if mp < 10 { mp + 2 } else { mp - 10 }).unwrap_or_default();
        let year = yoe + era * 400 + i64::from(mp >= 10);
        format!("{day} {} {year}", Words::of(MONTHS[month]))
    }
}
