//! The orders the store gives its threads.

use std::path::Path;

use super::{Page, StoreModel};
use crate::{catalog::App, flatpak::Installed, worker::Order};

impl StoreModel {
    /// The store opened on a `.flatpakref` (an app to install) or a
    /// `.flatpakrepo` (a remote to add): it does that once the catalogue is
    /// read, then shows the installed apps.
    #[must_use]
    pub fn open_file(path: &Path) -> Self {
        let mut model = Self::new();
        model.install_file(path);
        model
    }

    /// Installs the app a `.flatpakref` names, or adds the remote a
    /// `.flatpakrepo` describes, and shows the installed apps.
    pub fn install_file(&mut self, path: &Path) {
        self.order(Order::File(path.to_owned()));
        self.go(Page::Installed);
    }

    /// Fetches Flathub's catalogue again and looks for updates.
    pub fn refresh(&mut self) {
        self.order(Order::Refresh);
    }

    /// Installs `app` from Flathub.
    pub fn install(&mut self, app: &App) {
        self.order(Order::Install {
            id: app.id().to_owned(),
            name: app.component.name.clone(),
        });
    }

    /// Removes `app`, which is installed as `installed`.
    pub fn remove(&mut self, app: &App, installed: &Installed) {
        self.confirm = None;
        self.order(Order::Remove {
            id: app.id().to_owned(),
            name: app.component.name.clone(),
            installation: installed.installation.clone(),
        });
    }

    /// Updates `app`, or every app with an update waiting.
    pub fn update(&mut self, app: Option<&App>) {
        let one = app.map(|app| (app.id().to_owned(), app.component.name.clone()));
        self.order(Order::Update(one));
    }

    /// Updates the app with ID `id`, named `name`.
    pub fn update_named(&mut self, id: &str, name: &str) {
        self.order(Order::Update(Some((id.to_owned(), name.to_owned()))));
    }

    /// Opens installed `app` on the desktop.
    pub fn open(&mut self, app: &App) {
        let desktop = app
            .component
            .launchable
            .as_deref()
            .map_or(app.id(), |launchable| {
                launchable.trim_end_matches(".desktop")
            })
            .to_owned();
        self.order(Order::Open(desktop));
    }

    fn order(&mut self, order: Order) {
        if self.worker.send(order) {
            self.status = None;
            // Busy from the moment it is asked, not from when the thread
            // gets to it: every order ends in a Done, whose words replace
            // these, and a click in between must not send a second order.
            self.doing = Some("Working…".into());
        } else {
            self.status = Some(Err("The store's thread is not answering".into()));
        }
    }
}
