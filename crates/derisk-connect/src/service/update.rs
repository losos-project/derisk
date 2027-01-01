//! How far the system's own update is. An update goes into the half of the
//! disk that is not in use, whose label says its version from then on, so
//! nobody has to be asked.

use std::{cmp::Ordering, fs, path::Path};

use super::bus::Bus;

/// How far the update is, by the names phones know.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Update {
    /// There is none.
    Current,
    /// It is being downloaded and installed.
    Installing,
    /// It is used from the next start on.
    Restart,
}

impl Update {
    /// Its name in a packet.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Current => "current",
            Self::Installing => "installing",
            Self::Restart => "restart",
        }
    }
}

/// The version of the system that runs.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Version {
    image: String,
    version: String,
}

impl Version {
    /// This system's, if it is one that updates as a whole.
    #[must_use]
    pub fn running() -> Option<Self> {
        Self::read(&fs::read_to_string("/etc/os-release").ok()?)
    }

    /// The one that an os-release file's `text` names.
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        let field = |key: &str| {
            let mut lines = text.lines();
            let value = lines.find_map(|line| line.strip_prefix(key)?.strip_prefix('='))?;
            let value = value.trim_matches(['"', '\'']);
            (!value.is_empty()).then(|| value.to_owned())
        };
        Some(Self {
            image: field("IMAGE_ID")?,
            version: field("IMAGE_VERSION")?,
        })
    }

    /// The version by itself.
    #[must_use]
    pub const fn name(&self) -> &str {
        self.version.as_str()
    }

    /// How far its update is.
    #[must_use]
    pub fn update(&self, bus: &Bus) -> Update {
        let unit = "systemd-sysupdate-update.service";
        if bus.runs(unit).unwrap_or(false) {
            return Update::Installing;
        }
        let labels = fs::read_dir(Path::new("/dev/disk/by-partlabel"));
        let labels = labels.into_iter().flatten().flatten();
        let mut labels = labels.filter_map(|label| label.file_name().into_string().ok());
        if labels.any(|label| self.is_before(&label)) {
            Update::Restart
        } else {
            Update::Current
        }
    }

    /// Whether the partition labelled `label` holds a later version.
    fn is_before(&self, label: &str) -> bool {
        let of = label.strip_prefix(&self.image);
        let other = of.and_then(|rest| rest.strip_prefix('_'));
        other.is_some_and(|other| Self::compare(&self.version, other) == Ordering::Less)
    }

    /// Compares two versions, each number in them as a number.
    fn compare(one: &str, other: &str) -> Ordering {
        let parts = |version: &str| -> Vec<(u64, String)> {
            let chunks = version.split(|letter: char| !letter.is_ascii_alphanumeric());
            let split = chunks.map(|chunk| {
                let digits = chunk.chars().take_while(char::is_ascii_digit).count();
                let (number, rest) = chunk.split_at(digits);
                (number.parse().unwrap_or(0), rest.to_owned())
            });
            split.collect()
        };
        parts(one).cmp(&parts(other))
    }
}

#[cfg(test)]
mod tests;
