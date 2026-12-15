//! The Privacy page's state: the scanned Flatpak apps and what is selected.

use std::collections::BTreeMap;

use crate::flatpak::{App, Context, Dirs, FindInstallation, Installation, Portal, Scan};

/// An app's portal permissions, or why they can't be read, by app ID.
pub type PortalState = (String, Result<BTreeMap<Portal, bool>, String>);

/// How often the page looks again at an installation that is still
/// answering.
pub const WAITING: std::time::Duration = std::time::Duration::from_millis(250);

/// Privacy page state: the scanned apps and what is selected.
#[derive(Debug, Default)]
pub struct PrivacyUi {
    pub(crate) installation: Option<Box<dyn Installation>>,
    pub(crate) find: Option<FindInstallation>,
    pub(crate) apps: Option<Vec<App>>,
    /// Why there are no apps to show yet, and whether starting the
    /// installation's machine would help.
    pub(crate) notice: Option<(String, bool)>,
    pub(crate) global: Context,
    pub(crate) selected: Option<String>,
    pub(crate) filter: String,
    /// The selected app's portal permissions, or why they can't be read.
    pub(crate) portals: Option<PortalState>,
    pub(crate) status: Option<String>,
    /// The app ID being typed for the privacy display's list.
    pub(crate) new_app: String,
    /// The folder being typed for file search.
    pub(crate) new_folder: String,
}

impl PrivacyUi {
    /// Uses `dirs` instead of the standard Flatpak locations (for tests).
    pub fn with_dirs(dirs: Dirs) -> Self {
        Self {
            installation: Some(Box::new(dirs)),
            ..Self::default()
        }
    }

    /// Looks for Flatpak's apps with `find` first.
    pub fn with_finder(find: FindInstallation) -> Self {
        Self {
            find: Some(find),
            ..Self::default()
        }
    }

    /// Opens the page on the app `id`.
    pub fn select(&mut self, id: &str) {
        self.selected = Some(id.to_owned());
    }

    /// Reads the apps, or looks whether they are known yet. `again` looks
    /// afresh, for the installation too: a machine made since the page
    /// opened is found then.
    pub fn scan(&mut self, again: bool) {
        if (again || self.installation.is_none())
            && let Some(found) = self.find.and_then(|find| find())
        {
            let same = self
                .installation
                .as_ref()
                .is_some_and(|i| i.machine() == found.machine());
            if !same {
                self.installation = Some(found);
            }
        }
        if self.installation.is_none() {
            self.installation = Dirs::standard().map(|d| Box::new(d) as Box<dyn Installation>);
        }
        let Some(installation) = &mut self.installation else {
            self.apps = Some(Vec::new());
            return;
        };
        match installation.scan(again) {
            Scan::Apps { apps, global } => {
                self.global = global;
                self.apps = Some(apps);
                self.notice = None;
            }
            Scan::Waiting(line) => {
                self.apps = None;
                self.notice = Some((line, false));
            }
            Scan::Unavailable { reason, startable } => {
                self.apps = None;
                self.notice = Some((reason, startable));
            }
        }
    }

    /// The scanned apps, or `None` until the installation has answered.
    pub fn apps(&self) -> Option<&[App]> {
        self.apps.as_deref()
    }

    /// Why there are no apps yet, and whether starting the installation's
    /// machine would help.
    pub fn notice(&self) -> Option<&(String, bool)> {
        self.notice.as_ref()
    }

    /// The machine Flatpak runs in, when it is not this one.
    pub fn machine(&self) -> Option<String> {
        self.installation
            .as_ref()
            .and_then(|i| i.machine())
            .map(str::to_owned)
    }

    /// Takes the installation's latest word on what it is doing into
    /// [`Self::status`].
    pub fn poll_status(&mut self) {
        if let Some(status) = self.installation.as_mut().and_then(|i| i.status()) {
            self.status = Some(status);
        }
    }

    /// The line on what happened last, if any.
    pub fn status(&self) -> Option<&str> {
        self.status.as_deref()
    }

    /// The selected app's ID.
    pub fn selected(&self) -> Option<&str> {
        self.selected.as_deref()
    }

    /// What every app inherits.
    pub fn global(&self) -> &Context {
        &self.global
    }

    /// Starts the installation's machine.
    pub fn start(&mut self) {
        if let Some(installation) = &mut self.installation {
            installation.start();
        }
    }

    /// Forgets the selected app's portal answers, so they are read again.
    pub fn forget_portals(&mut self) {
        self.portals = None;
    }

    /// Stores `app`'s overrides, as the app at `index` now.
    pub fn save_app(&mut self, index: usize, app: App) {
        if let Some(installation) = &mut self.installation {
            self.status = Some(match installation.save_overrides(&app.id, &app.overrides) {
                Ok(()) => format!("Updated {}", app.name),
                Err(e) => format!("Could not update {}: {e}", app.name),
            });
        }
        if let Some(apps) = &mut self.apps {
            apps[index] = app;
        }
    }

    /// The portal answers for `app`, or `None` while they are being read.
    pub fn portal_answers(&mut self, app: &str) -> Option<&PortalState> {
        if self.portals.as_ref().is_none_or(|(id, _)| id != app) {
            let read = self.installation.as_mut()?.portal_permissions(app)?;
            self.portals = Some((app.to_owned(), read));
        }
        self.portals.as_ref()
    }

    /// Answers `portal` for `app` with `choice` (`None` asks again).
    pub fn answer_portal(&mut self, app: &App, portal: Portal, choice: Option<bool>) {
        if let Some(installation) = &mut self.installation {
            self.status = Some(match installation.set_portal(&app.id, portal, choice) {
                Ok(()) => format!("Updated {}", app.name),
                Err(e) => format!("Could not update {}: {e}", app.name),
            });
            self.portals = None;
        }
    }
}
