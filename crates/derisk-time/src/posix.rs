//! POSIX TZ rules, the footer of a TZif file.

use crate::{Clock, cursor::Cursor};

/// A POSIX TZ rule such as `CET-1CEST,M3.5.0,M10.5.0/3`: standard and
/// daylight offsets east of UTC in seconds, and when daylight time runs.
pub(crate) struct PosixTz {
    std: i64,
    dst: Option<(i64, Rule, Rule)>,
}

/// When daylight time starts or ends: a day of the year and the local time
/// of day, in seconds, at which it happens.
#[derive(Clone, Copy)]
pub(crate) enum Day {
    /// `Jn`: day 1 to 365, never counting 29 February.
    Julian(i64),
    /// `n`: day 0 to 365, counting 29 February.
    Zero(i64),
    /// `Mm.w.d`: weekday `d` (0 = Sunday) of week `w` (5 = last) of month `m`.
    Month(i64, i64, i64),
}

#[derive(Clone, Copy)]
pub(crate) struct Rule {
    pub(crate) day: Day,
    pub(crate) time: i64,
}

impl PosixTz {
    pub(crate) fn parse(s: &str) -> Option<Self> {
        let mut p = Cursor(s.as_bytes());
        p.name()?;
        // POSIX offsets count west of UTC; flip them to count east.
        let std = -p.offset()?;
        if p.0.is_empty() {
            return Some(Self { std, dst: None });
        }
        p.name()?;
        let dst = if p.0.first().is_some_and(|c| *c != b',') {
            -p.offset()?
        } else {
            std + 3600
        };
        // A zone name with no rule means the US rules POSIX defaults to.
        let (start, end) = if p.eat(b',') {
            let start = p.rule()?;
            p.eat(b',').then_some(())?;
            (start, p.rule()?)
        } else {
            let at2 = 2 * 3600;
            (
                Rule {
                    day: Day::Month(3, 2, 0),
                    time: at2,
                },
                Rule {
                    day: Day::Month(11, 1, 0),
                    time: at2,
                },
            )
        };
        Some(Self {
            std,
            dst: Some((dst, start, end)),
        })
    }

    pub(crate) fn offset_at(&self, at: i64) -> i64 {
        let Some((dst, start, end)) = self.dst else {
            return self.std;
        };
        let year = Clock::from_unix(at, self.std).year;
        // Daylight time starts by the standard clock and ends by the
        // daylight one, both given in local time.
        let begins = start.unix(year) - self.std;
        let ends = end.unix(year) - dst;
        let in_dst = if begins < ends {
            at >= begins && at < ends
        } else {
            // Southern hemisphere: daylight time spans the new year.
            at >= begins || at < ends
        };
        if in_dst { dst } else { self.std }
    }
}

impl Rule {
    /// Local seconds since the epoch at which this rule fires in `year`.
    fn unix(self, year: i32) -> i64 {
        let jan1 = days_from_civil(i64::from(year), 1, 1);
        let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
        let day = match self.day {
            Day::Julian(n) => jan1 + n - 1 + i64::from(leap && n >= 60),
            Day::Zero(n) => jan1 + n,
            Day::Month(m, w, d) => {
                let first = days_from_civil(i64::from(year), m, 1);
                // 1970-01-01 was a Thursday, weekday 4 counting from Sunday.
                let first_wd = (first + 4).rem_euclid(7);
                let mut day = first + (d - first_wd).rem_euclid(7) + (w - 1) * 7;
                let next = if m == 12 {
                    days_from_civil(i64::from(year) + 1, 1, 1)
                } else {
                    days_from_civil(i64::from(year), m + 1, 1)
                };
                while day >= next {
                    day -= 7;
                }
                day
            }
        };
        day * 86_400 + self.time
    }
}

/// Days since 1970-01-01 of a civil date (Howard Hinnant's `days_from_civil`).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}
