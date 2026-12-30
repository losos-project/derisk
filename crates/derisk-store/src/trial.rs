//! What came of opening an app as LosOS opens it, in LosOS's CI.
//!
//! One file has the results for all of a platform's apps. It comes as a Flatpak runtime from
//! LosOS's own remote, so flatpak checks its signature, keeps it for when
//! there is no network, and asks nobody about a single app.

use std::collections::HashMap;

use serde::Deserialize;

use crate::{appstream::Component, flatpak};

/// What the store says of an app.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Trial {
    /// It opened and showed something in a window.
    Works,
    /// It didn't, as this says.
    Problem(String),
    /// This version was not opened.
    NotTested,
}

impl Trial {
    /// A word or two for a list, which has none for an app that was not
    /// tested.
    #[must_use]
    pub fn mark(&self) -> Option<&'static str> {
        match self {
            Self::Works => Some("Works"),
            Self::Problem(_) => Some("Has problems"),
            Self::NotTested => None,
        }
    }

    /// The whole of it, for the app's page.
    #[must_use]
    pub fn told(&self) -> String {
        match self {
            Self::Works => "Works".to_owned(),
            Self::Problem(why) if why.is_empty() => "Has problems".to_owned(),
            Self::Problem(why) => format!("Has problems: {why}"),
            Self::NotTested => "Not tested yet".to_owned(),
        }
    }
}

/// An app's result, for one version of it.
#[derive(Clone, Debug, Deserialize)]
struct Result {
    version: String,
    works: bool,
    #[serde(default)]
    why: String,
}

/// The results for all apps, by ID.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Trials {
    apps: HashMap<String, Result>,
}

impl Trials {
    /// Where flatpak has the file for `platform`'s apps in an installation.
    #[must_use]
    pub fn path(installation: &str, platform: &str) -> String {
        let runtime = "runtime/org.losos.AppResults";
        let arch = flatpak::arch();
        format!("{installation}/{runtime}/{arch}/{platform}/active/files/apps.json")
    }

    /// The results in the file's `bytes`.
    ///
    /// # Errors
    /// When they are not what the file should hold.
    pub fn parse(bytes: &[u8]) -> std::result::Result<Self, String> {
        serde_json::from_slice(bytes).map_err(|error| error.to_string())
    }

    /// What is known of the version of `id` that the catalogue has. A result
    /// says nothing of any other version.
    #[must_use]
    pub fn of(&self, id: &str, component: &Component) -> Trial {
        let mut releases = component.releases.iter();
        let newest = releases.find(|release| !release.development);
        let tested = self.apps.get(id).filter(|result| {
            !result.version.is_empty() && newest.is_some_and(|r| r.version == result.version)
        });
        match tested {
            Some(result) if result.works => Trial::Works,
            Some(result) => Trial::Problem(result.why.clone()),
            None => Trial::NotTested,
        }
    }
}
