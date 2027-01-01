//! The Privacy page's state: the scanned Flatpak apps and what is selected.

use derisk_words::t;
use std::collections::BTreeMap;

use crate::flatpak::{self, App, Context, Dirs, Grant, Permission, Portal};

/// An app's portal permissions, or why they can't be read, by app ID.
pub type PortalState = (String, Result<BTreeMap<Portal, bool>, String>);

/// Privacy page state: the scanned apps and what is selected.
#[derive(Debug, Default)]
pub struct PrivacyUi {
    pub(crate) installation: Option<Dirs>,
    pub(crate) apps: Option<Vec<App>>,
    pub(crate) global: Context,
    pub(crate) selected: Option<String>,
    /// The selected app's portal permissions, or why they can't be read.
    pub(crate) portals: Option<PortalState>,
    /// The apps with a switch for [`Permission::jit`], or without one, as read so far.
    compilers: BTreeMap<String, bool>,
    pub(crate) status: Option<String>,
}

impl PrivacyUi {
    /// Uses `dirs` instead of the standard Flatpak locations (for tests).
    #[must_use]
    pub fn with_dirs(dirs: Dirs) -> Self {
        Self {
            installation: Some(dirs),
            ..Self::default()
        }
    }

    /// Opens the page on the app `id`.
    pub fn select(&mut self, id: &str) {
        self.selected = Some(id.to_owned());
    }

    /// Reads the apps and the overrides every one gets.
    pub fn scan(&mut self) {
        if self.installation.is_none() {
            self.installation = Dirs::standard();
        }
        self.apps = Some(match &self.installation {
            Some(dirs) => {
                self.global = dirs.global_overrides();
                self.compilers.clear();
                dirs.apps()
            }
            None => Vec::new(),
        });
    }

    /// The scanned apps, or `None` before the first scan.
    #[must_use]
    pub fn apps(&self) -> Option<&[App]> {
        self.apps.as_deref()
    }

    /// The line on what happened last, if any.
    #[must_use]
    pub fn status(&self) -> Option<&str> {
        self.status.as_deref()
    }

    /// The selected app's ID.
    #[must_use]
    pub fn selected(&self) -> Option<&str> {
        self.selected.as_deref()
    }

    /// What every app inherits.
    #[must_use]
    pub fn global(&self) -> &Context {
        &self.global
    }

    /// Whether the app at `index` has a switch for [`Permission::jit`]. Flatpak is asked
    /// once, and its answer counts as what the app asks for.
    pub fn has_jit_switch(&mut self, index: usize) -> bool {
        let Some(app) = self.apps.as_mut().and_then(|apps| apps.get_mut(index)) else {
            return false;
        };
        *self.compilers.entry(app.id.clone()).or_insert_with(|| {
            let (may, jit) = (app.may_compile(), Permission::jit());
            let given = may.unwrap_or_default().then_some(Grant::Yes);
            app.requested.set(jit.key, jit.value, given);
            may.is_some()
        })
    }

    /// Forgets the selected app's portal answers, so they are read again.
    pub fn forget_portals(&mut self) {
        self.portals = None;
    }

    /// Stores `app`'s overrides, as the app at `index` now.
    pub fn save_app(&mut self, index: usize, app: App) {
        if let Some(dirs) = &self.installation {
            self.status = Some(match dirs.save_overrides(&app.id, &app.overrides) {
                Ok(()) => t!("Updated %{name}", name = app.name),
                Err(e) => t!(
                    "Could not update %{name}: %{error}",
                    name = app.name,
                    error = e
                ),
            });
        }
        if let Some(apps) = &mut self.apps {
            apps[index] = app;
        }
    }

    /// The portal answers for `app`, read once until forgotten.
    pub fn portal_answers(&mut self, app: &str) -> &PortalState {
        let known = self.portals.take().filter(|(id, _)| id == app);
        self.portals.insert(known.unwrap_or_else(|| {
            let read = flatpak::portal_permissions(app).map_err(|e| e.0);
            (app.to_owned(), read)
        }))
    }

    /// Answers `portal` for `app` with `choice` (`None` asks again).
    pub fn answer_portal(&mut self, app: &App, portal: Portal, choice: Option<bool>) {
        self.status = Some(match flatpak::set_portal(&app.id, portal, choice) {
            Ok(()) => t!("Updated %{name}", name = app.name),
            Err(e) => t!(
                "Could not update %{name}: %{error}",
                name = app.name,
                error = e.0
            ),
        });
        self.portals = None;
    }
}
