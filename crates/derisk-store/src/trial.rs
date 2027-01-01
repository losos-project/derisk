//! What came of opening an app as LosOS opens it, in LosOS's CI.
//!
//! One file has the results for all of a platform's apps. It comes as a Flatpak runtime from
//! LosOS's own remote, so flatpak checks its signature, keeps it for when
//! there is no network, and asks nobody about a single app.

use derisk_words::t;
use std::collections::HashMap;

use serde::Deserialize;

use crate::appstream::Component;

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
            Self::Works => Some(t!("Works")),
            Self::Problem(_) => Some(t!("Has problems")),
            Self::NotTested => None,
        }
    }

    /// The whole of it, for the app's page.
    #[must_use]
    pub fn told(&self) -> String {
        match self {
            Self::Works => t!("Works").to_owned(),
            Self::Problem(why) if why.is_empty() => t!("Has problems").to_owned(),
            Self::Problem(why) => t!("Has problems: %{why}", why),
            Self::NotTested => t!("Not tested yet").to_owned(),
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
    /// The runtime the results come as, a branch for each platform.
    #[cfg(not(target_arch = "wasm32"))]
    const RUNTIME: &str = "org.losos.AppResults";

    /// The results for `platform`'s apps, where flatpak has them, by what
    /// `read` finds at a path.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn find(
        setup: &derisk_flatpak::Setup,
        platform: &str,
        read: impl Fn(&str) -> std::result::Result<Vec<u8>, String>,
    ) -> Option<Self> {
        let mut folders = setup.runtimes(Self::RUNTIME, platform);
        let bytes = folders.find_map(|folder| read(&format!("{folder}/apps.json")).ok())?;
        Self::parse(&bytes)
            .inspect_err(|error| tracing::warn!(%platform, %error, "cannot read the test results"))
            .ok()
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
