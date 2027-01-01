//! The calendars a person added, and the copies kept of them.

use std::{
    io::{self, Write as _},
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};

use derisk_sys::{
    env, fs, time,
    unix::{DirBuilderExt as _, OpenOptionsExt as _},
};
use serde::{Deserialize, Serialize};

use crate::{Calendar, Problem, Source};

/// A calendar a person added.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    /// What its copy is called; no other calendar has or had it.
    id: u64,
    /// What it is called.
    pub name: String,
    /// Where it comes from.
    pub source: Source,
    /// Whether its events show.
    pub shown: bool,
}

/// The folder the calendars are kept in: `list.json`, and a copy of each,
/// which shows without a network or after its file is gone.
#[derive(Clone, Debug)]
pub struct Shelf(PathBuf);

impl Shelf {
    /// How old the copy of a link may be before it is fetched again.
    const FRESH: Duration = Duration::from_mins(15);

    /// The person's own, `$XDG_DATA_HOME/derisk/calendars`, unless they have
    /// no home.
    #[must_use]
    pub fn own() -> Option<Self> {
        let set = |name| env::var_os(name).filter(|dir| !dir.is_empty());
        let data = set("XDG_DATA_HOME").map(PathBuf::from);
        let home = || set("HOME").map(|home| Path::new(&home).join(".local/share"));
        Some(Self::at(data.or_else(home)?.join("derisk/calendars")))
    }

    /// The one in the folder `dir`.
    #[must_use]
    pub const fn at(dir: PathBuf) -> Self {
        Self(dir)
    }

    /// The calendars in it, in the order they were added.
    #[must_use]
    pub fn entries(&self) -> Vec<Entry> {
        let list = fs::read(self.0.join("list.json")).unwrap_or_default();
        serde_json::from_slice(&list).unwrap_or_default()
    }

    /// Adds the calendar at `source`, which has to be there now.
    ///
    /// # Errors
    ///
    /// When it cannot be read, is no calendar, or is added already.
    pub fn add(&self, source: Source) -> Result<Entry, Problem> {
        let twice = |entry: &Entry| entry.source == source;
        if self.entries().iter().any(twice) {
            return Err(Problem::Twice);
        }
        let file = source.fetch()?;
        let calendar = Calendar::read(&file).ok_or(Problem::NotCalendar)?;
        let name = calendar.name().map(str::to_owned);
        // The list as it is after the fetch, which took a while.
        let mut entries = self.entries();
        let last = entries.iter().map(|entry| entry.id).max().unwrap_or(0);
        let now = time::now().duration_since(SystemTime::UNIX_EPOCH);
        let now = now.map_or(0, |now| now.as_secs());
        let entry = Entry {
            id: now.max(last + 1),
            name: name.unwrap_or_else(|| source.name()),
            source,
            shown: true,
        };
        self.write(&Self::copy(&entry), &file)?;
        entries.push(entry.clone());
        self.keep(&entries)?;
        Ok(entry)
    }

    /// Takes `entry` out, with its copy. Its own file stays.
    ///
    /// # Errors
    ///
    /// When the list cannot be written.
    pub fn remove(&self, entry: &Entry) -> io::Result<()> {
        let mut entries = self.entries();
        entries.retain(|other| other.id != entry.id);
        self.keep(&entries)?;
        match fs::remove_file(self.0.join(Self::copy(entry))) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    /// Shows the events of `entry`, or hides them.
    ///
    /// # Errors
    ///
    /// When the list cannot be written.
    pub fn show(&self, entry: &Entry, shown: bool) -> io::Result<()> {
        let mut entries = self.entries();
        let found = entries.iter_mut().find(|other| other.id == entry.id);
        if let Some(found) = found {
            found.shown = shown;
        }
        self.keep(&entries)
    }

    /// The calendar `entry` as it was last read.
    #[must_use]
    pub fn calendar(&self, entry: &Entry) -> Option<Calendar> {
        Calendar::read(&fs::read(self.0.join(Self::copy(entry))).ok()?)
    }

    /// Reads `entry` again from where it comes from, if its copy is old, and
    /// says whether it is another one now. What cannot be read, or is no
    /// calendar, leaves the copy as it is.
    ///
    /// # Errors
    ///
    /// Why it could not be read again.
    pub fn refresh(&self, entry: &Entry) -> Result<bool, Problem> {
        let copy = self.0.join(Self::copy(entry));
        let written = |path: &Path| fs::metadata(path).and_then(|file| file.modified()).ok();
        let kept = written(&copy);
        let fresh = match &entry.source {
            // A file that is gone was still added.
            Source::File(path) => written(path).is_none_or(|own| kept > Some(own)),
            Source::Link(_) => kept.is_some_and(|kept| {
                let age = time::now().duration_since(kept);
                age.is_ok_and(|age| age < Self::FRESH)
            }),
        };
        if fresh {
            return Ok(false);
        }
        let file = entry.source.fetch()?;
        if Calendar::read(&file).is_none() {
            return Err(Problem::NotCalendar);
        }
        let changed = fs::read(&copy).map_or(true, |kept| kept != file);
        // It may have been removed meanwhile.
        if !self.entries().iter().any(|other| other.id == entry.id) {
            return Ok(false);
        }
        self.write(&Self::copy(entry), &file)?;
        Ok(changed)
    }

    fn copy(entry: &Entry) -> String {
        format!("{}.ics", entry.id)
    }

    fn keep(&self, entries: &[Entry]) -> io::Result<()> {
        self.write("list.json", &serde_json::to_vec_pretty(entries)?)
    }

    /// Writes the file `name` whole or not at all, for nobody else to read.
    fn write(&self, name: &str, bytes: &[u8]) -> io::Result<()> {
        let mut folder = fs::DirBuilder::new();
        folder.recursive(true).mode(0o700).create(&self.0)?;
        let new = self
            .0
            .join(format!("{name}.{}.new", derisk_sys::process::id()));
        let mut options = fs::OpenOptions::new();
        options.write(true).create(true).truncate(true).mode(0o600);
        options.open(&new)?.write_all(bytes)?;
        fs::rename(&new, self.0.join(name))
    }
}
