//! Reading a POSIX TZ string.

use crate::posix::{Day, Rule};

/// Reads a POSIX TZ string front to back.
pub(crate) struct Cursor<'a>(pub(crate) &'a [u8]);

impl Cursor<'_> {
    pub(crate) fn eat(&mut self, c: u8) -> bool {
        let hit = self.0.first() == Some(&c);
        if hit {
            self.0 = &self.0[1..];
        }
        hit
    }

    /// A zone abbreviation: letters, or anything quoted in `<>` (`<+03>`).
    pub(crate) fn name(&mut self) -> Option<()> {
        let len = if self.eat(b'<') {
            let end = self.0.iter().position(|c| *c == b'>')?;
            end + 1
        } else {
            self.0
                .iter()
                .take_while(|c| c.is_ascii_alphabetic())
                .count()
        };
        (len >= 1).then(|| self.0 = &self.0[len..])
    }

    pub(crate) fn number(&mut self) -> Option<i64> {
        let len = self.0.iter().take_while(|c| c.is_ascii_digit()).count();
        let n = std::str::from_utf8(&self.0[..len]).ok()?.parse().ok()?;
        self.0 = &self.0[len..];
        Some(n)
    }

    /// `[+-]hh[:mm[:ss]]` in seconds; also the time of a rule, which may run
    /// past 24 hours or below zero.
    pub(crate) fn offset(&mut self) -> Option<i64> {
        let sign = if self.eat(b'-') {
            -1
        } else {
            self.eat(b'+');
            1
        };
        let mut secs = self.number()? * 3600;
        if self.eat(b':') {
            secs += self.number()? * 60;
            if self.eat(b':') {
                secs += self.number()?;
            }
        }
        Some(sign * secs)
    }

    pub(crate) fn rule(&mut self) -> Option<Rule> {
        let day = if self.eat(b'J') {
            Day::Julian(self.number()?)
        } else if self.eat(b'M') {
            let m = self.number()?;
            self.eat(b'.').then_some(())?;
            let w = self.number()?;
            self.eat(b'.').then_some(())?;
            Day::Month(m, w, self.number()?)
        } else {
            Day::Zero(self.number()?)
        };
        let time = if self.eat(b'/') {
            self.offset()?
        } else {
            2 * 3600
        };
        Some(Rule { day, time })
    }
}
