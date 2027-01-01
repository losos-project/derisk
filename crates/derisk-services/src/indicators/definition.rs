//! What the system says of an icon.

use std::{fs, io, path::Path};

use derisk_bar::{Indicator, Page};
use derisk_words::Words;
use serde::Deserialize;

/// A file in `/etc/derisk/indicators`.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Definition {
    /// The name of its file, without `.json`.
    #[serde(skip)]
    pub(super) id: String,
    /// The units that it stands for.
    pub(super) units: Vec<String>,
    states: Vec<State>,
    opens: Option<Page>,
}

/// One of the states a unit can be in.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct State {
    /// How the unit's status starts in it.
    status: String,
    /// What it says then. Without one it says the status itself.
    label: Option<String>,
    /// The file with its drawing, and once read the drawing.
    svg: String,
}

impl Definition {
    pub(super) fn read(path: &Path) -> io::Result<Self> {
        let mut read: Self = serde_json::from_slice(&fs::read(path)?)?;
        for state in &mut read.states {
            state.svg = fs::read_to_string(&state.svg)?;
        }
        let name = path.file_stem().unwrap_or_default();
        read.id = name.to_string_lossy().into_owned();
        Ok(read)
    }

    /// What to show while a unit has this `status`.
    pub(super) fn indicator(&self, status: &str) -> Option<Indicator> {
        let mut known = self.states.iter();
        let state = known.find(|state| status.starts_with(&state.status))?;
        let percent = status.rsplit('(').next();
        let percent = percent.and_then(|words| words.split_once('%')?.0.parse().ok());
        let label = state.label.as_deref().unwrap_or(status);
        Some(Indicator {
            id: self.id.clone(),
            label: Words::known(label).unwrap_or(label).to_owned(),
            svg: state.svg.clone(),
            percent: percent.filter(|percent| *percent <= 100),
            opens: self.opens.clone(),
        })
    }
}
