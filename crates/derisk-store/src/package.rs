//! A package file opened in the store: LosOS's `losos-packages` looks into
//! it, says which system it is for, and hands it over.

use std::path::Path;

use serde::Deserialize;

/// The program itself.
pub const PACKAGES: &str = "losos-packages";

/// What `losos-packages about` says of a file.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct Package {
    /// The file's name.
    pub name: String,
    /// What it is, as in "a Windows program".
    pub what: String,
    /// The system it is for.
    pub system: String,
    /// What it can do once it is open.
    pub reach: String,
    /// What it takes to have the system, when it is not set up.
    pub setup: Option<String>,
    /// Whether it is installed there, and not only opened.
    pub installs: bool,
}

impl Package {
    /// Reads what the program printed.
    ///
    /// # Errors
    /// When it is not what it prints.
    pub fn parse(about: &str) -> Result<Self, String> {
        serde_json::from_str(about).map_err(|error| format!("{PACKAGES}: {error}"))
    }

    /// Whether the store itself takes the file at `path`: one that names an
    /// app or a remote for Flatpak, and holds neither.
    #[must_use]
    pub fn is_own(path: &Path) -> bool {
        let own = ["flatpakref", "flatpakrepo"];
        path.extension()
            .is_some_and(|ending| own.iter().any(|own| ending.eq_ignore_ascii_case(own)))
    }

    /// What the button that hands it over says.
    #[must_use]
    pub fn verb(&self) -> String {
        match (self.installs, self.system.as_str()) {
            (true, "Flatpak") => "Install".to_owned(),
            (true, system) => format!("Install in {system}"),
            (false, system) => format!("Open in {system}"),
        }
    }

    /// What to tell the person once that is done.
    #[must_use]
    pub fn done(&self) -> String {
        let (name, system) = (&self.name, &self.system);
        match (&self.setup, self.installs) {
            (Some(_), true) => format!("{name} is installed once {system} is set up"),
            (Some(_), false) => format!("{name} opens once {system} is set up"),
            (None, true) => format!("Installed {name}"),
            (None, false) => format!("Opened {name} in {system}"),
        }
    }
}
