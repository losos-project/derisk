//! The apps that open something.

use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

/// An app that could open it.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct App {
    id: String,
    name: String,
    icon: String,
}

impl App {
    /// The app `id`, called `name`, with an icon by its name in the icon
    /// theme or its path.
    pub fn new(id: impl Into<String>, name: impl Into<String>, icon: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            icon: icon.into(),
        }
    }

    /// What the answer calls it.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// What people call it.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Its icon.
    #[must_use]
    pub fn icon(&self) -> &str {
        &self.icon
    }
}

/// Something to open, and the apps to choose from. The answer is the ID of
/// one of them, and another offer on the dialog's input replaces this one.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct Offer {
    what: String,
    window: String,
    apps: Vec<App>,
}

impl Offer {
    /// Offers `apps` for what a person knows as `what`, such as a file's
    /// name, for the window that portals name `window`.
    pub fn new(
        what: impl Into<String>,
        window: impl Into<String>,
        apps: impl IntoIterator<Item = App>,
    ) -> Self {
        Self {
            what: what.into(),
            window: window.into(),
            apps: apps.into_iter().collect(),
        }
    }

    /// The same with other apps to choose from.
    #[must_use]
    pub fn with(mut self, apps: impl IntoIterator<Item = App>) -> Self {
        self.apps = apps.into_iter().collect();
        self
    }

    /// What is to be opened, or nothing when the app did not say.
    #[must_use]
    pub fn what(&self) -> &str {
        &self.what
    }

    /// The window of the app that asks, as portals name one.
    #[must_use]
    pub fn window(&self) -> &str {
        &self.window
    }

    /// The apps, best first.
    #[must_use]
    pub fn apps(&self) -> &[App] {
        &self.apps
    }
}
