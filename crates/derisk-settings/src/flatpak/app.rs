//! An installed app: what it asks for and the user's overrides of it.

use super::{Context, Grant, Key};

/// An installed Flatpak app.
#[derive(Clone, Debug, PartialEq)]
pub struct App {
    /// The app ID, e.g. `org.gnome.Maps`.
    pub id: String,
    /// Its name from its desktop file, else the ID.
    pub name: String,
    /// Installed for this user rather than system-wide.
    pub user: bool,
    /// What the app asks for, from its metadata.
    pub requested: Context,
    /// The user's overrides for this app.
    pub overrides: Context,
}

impl App {
    /// The app `id`, called `name` and installed for the user or not, from
    /// its `metadata` keyfile and the user's `overrides` of it, as they are
    /// in an installation's files.
    #[must_use]
    pub fn from_files(
        id: String,
        name: String,
        user: bool,
        metadata: &str,
        overrides: &str,
    ) -> App {
        App {
            requested: Context::parse(metadata),
            overrides: Context::parse(overrides),
            id,
            name,
            user,
        }
    }

    /// What the app gets when nobody has a say: what it asks for, and the
    /// graphics card, which LosOS gives every app.
    fn given(&self, key: Key, value: &str) -> Option<Grant> {
        if (key, value) == (Key::Devices, "dri") {
            return Some(Grant::Yes);
        }
        self.requested.get(key, value)
    }

    /// Whether `perm` is in effect, after the global and the app's own
    /// overrides.
    #[must_use]
    pub fn effective(&self, global: &Context, key: Key, value: &str) -> Option<Grant> {
        self.overrides
            .get(key, value)
            .or_else(|| global.get(key, value))
            .or_else(|| self.given(key, value))
            .filter(|g| *g != Grant::No)
    }

    /// Turns a permission on or off: clears the override when that matches
    /// what the app gets anyway, else records it.
    pub fn switch(&mut self, global: &Context, key: Key, value: &str, on: bool) {
        let without = global
            .get(key, value)
            .or_else(|| self.given(key, value))
            .is_some_and(|g| g != Grant::No);
        let grant = (on != without).then_some(if on { Grant::Yes } else { Grant::No });
        self.overrides.set(key, value, grant);
    }
}
