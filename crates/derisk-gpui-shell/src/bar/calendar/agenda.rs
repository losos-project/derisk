//! What is in the person's calendars, read off the drawing thread.

use derisk_calendar::{Calendar, NaiveDate, Occurrence, Shelf, Zone};

/// The calendars that show, each with its place in the person's list.
#[derive(Default)]
pub(super) struct Agenda(Vec<(usize, Calendar)>);

/// Something that is on, and the place of its calendar in the list.
pub(super) struct On {
    pub(super) calendar: usize,
    pub(super) what: Occurrence,
}

impl Agenda {
    /// Whether any calendar shows.
    pub(super) fn any() -> bool {
        let entries = Shelf::own().map(|shelf| shelf.entries());
        entries.is_some_and(|entries| entries.iter().any(|entry| entry.shown))
    }

    /// Reads the copies of the calendars that show.
    pub(super) fn read() -> Self {
        let read = || {
            let shelf = Shelf::own()?;
            let entries = shelf.entries().into_iter().enumerate();
            let shown = entries.filter(|(_, entry)| entry.shown);
            let read = shown.filter_map(|(at, entry)| Some((at, shelf.calendar(&entry)?)));
            Some(Self(read.collect()))
        };
        Self::apart(read).flatten().unwrap_or_default()
    }

    /// Fetches the calendars that are old, and says whether any is another
    /// one now. Settings says why one could not be.
    pub(super) fn refresh() -> bool {
        let refresh = || {
            let Some(shelf) = Shelf::own() else {
                return false;
            };
            let fetched = shelf.entries().into_iter().map(|entry| {
                let fetched = shelf.refresh(&entry);
                fetched
                    .inspect_err(|error| tracing::warn!("calendar {}: {error}", entry.name))
                    .unwrap_or(false)
            });
            fetched.fold(false, |any, changed| any | changed)
        };
        Self::apart(refresh).unwrap_or(false)
    }

    /// What is on from `first` to `last`, in order.
    pub(super) fn between(&self, first: NaiveDate, last: NaiveDate) -> Vec<On> {
        let all = || {
            let here = Zone::here();
            let mut all = Vec::new();
            for (calendar, events) in &self.0 {
                let on = events.between(first, last, &here).into_iter();
                let calendar = *calendar;
                all.extend(on.map(|what| On { calendar, what }));
            }
            all.sort_by_key(|on| (!on.what.whole_days, on.what.start, on.what.end));
            all
        };
        Self::apart(all).unwrap_or_default()
    }

    /// Runs `work` on a thread of its own. A calendar is whatever its server
    /// sends, and the session must outlive a fault in reading it.
    fn apart<T: Send>(work: impl FnOnce() -> T + Send) -> Option<T> {
        std::thread::scope(|scope| scope.spawn(work).join().ok())
    }
}
