//! The orders the store gives its threads. An installed app is one
//! whether the catalogue lists it or not, so each names it by its ID.

use derisk_words::t;
use std::path::Path;

use super::{Page, StoreModel};
use crate::{Package, worker::Order};

impl StoreModel {
    /// The store opened on a `.flatpakref` (an app to install) or a
    /// `.flatpakrepo` (a remote to add): it does that once the catalogue is
    /// read, then shows the installed apps. Any other package gets a page.
    #[must_use]
    pub fn open_file(path: &Path) -> Self {
        let mut model = Self::new();
        if Package::is_own(path) {
            model.install_file(path);
        } else {
            model.open_package(path);
        }
        model
    }

    /// Installs the app a `.flatpakref` names, or adds the remote a
    /// `.flatpakrepo` describes, and shows the installed apps.
    pub fn install_file(&mut self, path: &Path) {
        self.order(Order::File(path.to_owned()));
        self.go(Page::Installed);
    }

    /// Fetches the remotes' catalogues again and looks for updates, and for the
    /// reviews that could not be had.
    pub fn refresh(&mut self) {
        self.forget_failed();
        self.order(Order::Refresh);
    }

    /// Installs app `id`: from its remote, or in the system it is for.
    pub fn install(&mut self, id: &str) {
        if self.get(id) {
            return;
        }
        let name = self.name(id);
        let app = self.catalog.as_ref().and_then(|catalog| catalog.get(id));
        let found = app.and_then(|app| app.remote().cloned().zip(app.component.bundle.clone()));
        let Some((remote, whole)) = found else {
            self.status = Some(Err(t!("No remote has %{name}", name)));
            return;
        };
        self.order(Order::Install {
            remote,
            whole,
            name,
        });
    }

    /// Removes app `id` from the installation it is in.
    pub fn remove(&mut self, id: &str) {
        self.confirm = None;
        let Some(installed) = self.installed.get(id) else {
            return;
        };
        if installed.comes_with_the_system() {
            return;
        }
        self.order(Order::Remove {
            id: id.to_owned(),
            name: self.name(id),
            installation: installed.installation.clone(),
        });
    }

    /// Updates app `id`, or every app with an update waiting.
    pub fn update(&mut self, id: Option<&str>) {
        let one = id.map(|id| (id.to_owned(), self.name(id)));
        self.order(Order::Update(one));
    }

    /// Opens installed app `id` on the desktop.
    pub fn open(&mut self, id: &str) {
        if self.open_on_phone(id) {
            return;
        }
        self.order(Order::Open(id.to_owned()));
    }

    /// Calls off what the thread is doing, if it can be. It ends soon
    /// after, and what is done of it by then is told as it is.
    pub fn cancel(&mut self) {
        if std::mem::take(&mut self.stoppable) {
            self.worker.cancel();
            self.doing = Some(t!("Cancelling").into());
        }
    }

    pub(super) fn order(&mut self, order: Order) {
        if self.worker.send(order) {
            self.status = None;
            self.next = None;
            // Busy from the moment it is asked, not from when the thread
            // gets to it: every order ends in a Done, whose words replace
            // these, and a click in between must not send a second order.
            self.doing = Some(t!("Working…").into());
        } else {
            self.status = Some(Err(t!("The store's thread is not answering").into()));
        }
    }
}
