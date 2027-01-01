//! Time zones: the system's, and those a calendar describes itself.

use std::{collections::HashMap, path::Path, sync::Arc};

use chrono::{DateTime, NaiveDateTime};
use derisk_sys::{env, fs};

use crate::{component::Component, length::Length, written::Written};

/// A time zone.
#[derive(Clone, Debug)]
pub struct Zone(Arc<Rules>);

#[derive(Debug)]
enum Rules {
    Utc,
    /// A time zone file (TZif).
    File(Vec<u8>),
    /// A calendar's own `VTIMEZONE`.
    Written(Written),
}

impl Zone {
    /// Coordinated universal time.
    #[must_use]
    pub fn utc() -> Self {
        Self(Arc::new(Rules::Utc))
    }

    /// The zone this computer is set to, or UTC when it has none.
    #[must_use]
    pub fn here() -> Self {
        Self::file(Path::new("/etc/localtime")).unwrap_or_else(Self::utc)
    }

    /// The system's zone `name`, such as `Europe/Bratislava`.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        let plain = |part: &str| !part.is_empty() && !part.starts_with('.');
        if !name.split('/').all(plain) {
            return None;
        }
        let set = env::var_os("TZDIR").filter(|dir| !dir.is_empty());
        let usual = ["/etc/zoneinfo", "/usr/share/zoneinfo"].map(Into::into);
        let mut places = set.into_iter().chain(usual);
        places.find_map(|dir| Self::file(&Path::new(&dir).join(name)))
    }

    fn file(path: &Path) -> Option<Self> {
        let bytes = fs::read(path).ok()?;
        derisk_time::utc_offset(&bytes, 0)?;
        Some(Self(Arc::new(Rules::File(bytes))))
    }

    /// Seconds east of UTC at `unix`, seconds since 1970.
    fn offset(&self, unix: i64) -> i64 {
        match &*self.0 {
            Rules::Utc => 0,
            Rules::File(bytes) => derisk_time::utc_offset(bytes, unix).unwrap_or(0),
            Rules::Written(written) => written.offset(unix),
        }
    }

    /// What a clock there shows at `unix`.
    pub(crate) fn wall(&self, unix: i64) -> NaiveDateTime {
        let local = unix.saturating_add(self.offset(unix));
        DateTime::from_timestamp(local, 0)
            .unwrap_or_default()
            .naive_utc()
    }

    /// When a clock there shows `wall`: the first time, if it does twice as
    /// daylight time ends, and as if it had not changed yet, if it never does
    /// as that starts.
    pub(crate) fn unix(&self, wall: NaiveDateTime) -> i64 {
        let wall = wall.and_utc().timestamp();
        let before = self.offset(wall - Length::DAY);
        let after = self.offset(wall + Length::DAY);
        let fits = |offset: &i64| self.offset(wall - offset) == *offset;
        let offset = [before, after].into_iter().find(fits);
        wall - offset.unwrap_or(before)
    }
}

/// The zones the events of one calendar name.
#[derive(Debug, Default)]
pub(crate) struct Zones(HashMap<String, Option<Zone>>);

impl Zones {
    /// The zones in `calendar`. The system's rules win over the calendar's:
    /// they are kept up to date, and go back further.
    pub(crate) fn read(&mut self, calendar: &Component) {
        for part in calendar.parts("VTIMEZONE") {
            let Some(name) = part.line("TZID").map(|line| line.value.trim().to_owned()) else {
                continue;
            };
            let zone = Self::system(&name).or_else(|| {
                let written = Written::read(part)?;
                Some(Zone(Arc::new(Rules::Written(written))))
            });
            self.0.insert(name, zone);
        }
    }

    /// Looks up the zones the lines of `part` name without describing them.
    pub(crate) fn name(&mut self, part: &Component) {
        let lines = ["DTSTART", "DTEND", "RECURRENCE-ID", "EXDATE", "RDATE"]
            .into_iter()
            .flat_map(|name| part.lines(name));
        for name in lines.filter_map(|line| line.parameter("TZID")) {
            if !self.0.contains_key(name) {
                self.0.insert(name.to_owned(), Self::system(name));
            }
        }
    }

    /// The system's zone a calendar calls `name`, which some programs write
    /// behind a prefix of their own: `/example.org/20270101/Europe/Bratislava`.
    fn system(name: &str) -> Option<Zone> {
        let starts = name.match_indices('/').map(|(at, _)| at + 1);
        let mut names = std::iter::once(0).chain(starts).map(|at| &name[at..]);
        names.find_map(Zone::named)
    }

    /// The zone called `name`, or none to take its times as the person's own.
    pub(crate) fn get(&self, name: &str) -> Option<Zone> {
        self.0.get(name).cloned().flatten()
    }
}
