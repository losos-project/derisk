//! Fetching and reading the remotes' catalogues.

use derisk_words::t;
use std::sync::Arc;

use derisk_flatpak::Setup;

use super::{super::Event, orders::Orders};
use crate::{App, Remote, appstream, catalog::Catalog, trial::Trials, unfetched::Unfetched};

/// Why there is no app to show: one that cannot be read comes before one
/// that is not there.
#[derive(Default)]
struct Unread {
    damaged: Option<String>,
    missing: Option<String>,
}

impl Orders<'_> {
    /// Fetches the catalogues of `remotes`, which any user may do without a
    /// password, and says why the first of those that failed did.
    fn fetch<'a>(&self, remotes: impl Iterator<Item = &'a Arc<Remote>>) -> Result<(), String> {
        let mut fetched = Ok(());
        for remote in remotes {
            self.stoppable(&t!("Fetching %{title}'s catalogue", title = remote.title));
            let args = ["update", "--appstream", remote.flag(), &remote.name];
            if let Err(error) = self.flatpak(&args) {
                let why = self.unfetched(remote, error);
                fetched = fetched.and(Err(why));
            }
            if self.stop.asked() {
                break;
            }
        }
        fetched
    }

    /// Fetches those of every remote that lists its apps.
    fn fetch_all(&self) -> Result<(), String> {
        self.fetch(self.computer.look_again()?.listed())
    }

    /// Why `remote`'s could not be fetched. flatpak says the same of a
    /// remote that is switched off or whose key is wrong as of no network,
    /// so listing the remote is asked, which tells them apart.
    fn unfetched(&self, remote: &Remote, error: String) -> String {
        if self.stop.asked() {
            return t!("Fetching it was cancelled.").into();
        }
        if !Unfetched::hides_why(&error) {
            return self.computer.told(error);
        }
        let columns = "--columns=application";
        let list = ["remote-ls", remote.flag(), &remote.name, "--app", columns];
        match self.flatpak.run(&list, &self.stop, &mut |_| {}) {
            Ok(_) => error,
            Err(why) => self.computer.told(why),
        }
    }

    /// Reads the catalogues and sends them, or why there is none. Only when
    /// no remote has one that can be read are they fetched: a new computer,
    /// a first boot offline, or a file cut short.
    pub(super) fn first(&self) {
        self.doing(t!("Reading the catalogue"));
        let catalog = self
            .read()
            .or_else(|_| self.fetch_all().and_then(|()| self.read()));
        self.tell(Event::Catalog(catalog));
    }

    /// Fetches the catalogues anew, once, and sends what is then there to
    /// read. Where one cannot be fetched the one from before stays.
    pub(super) fn refresh(&self) -> Result<String, String> {
        let fetched = self.fetch_all();
        self.doing(t!("Reading the catalogue"));
        let catalog = self
            .read()
            .map_err(|error| fetched.clone().err().unwrap_or(error));
        let done = match &catalog {
            Ok(_) => fetched.map(|()| t!("The catalogue is up to date").into()),
            Err(error) => Err(error.clone()),
        };
        // The one that was read before is not lost with its file.
        if catalog.is_ok() || !self.has_catalogue.get() {
            self.tell(Event::Catalog(catalog));
        }
        done
    }

    /// Fetches the catalogues of remotes that an opened file brought.
    pub(super) fn added(&self) {
        let before = self.computer.setup().unwrap_or_default();
        let Ok(after) = self.computer.look_again() else {
            return;
        };
        let known = |remote: &Arc<Remote>| before.remotes().contains(remote);
        let mut new = after.listed().filter(|remote| !known(remote)).peekable();
        if new.peek().is_none() {
            return;
        }
        if let Err(error) = self.fetch(new) {
            tracing::warn!(%error, "cannot fetch a new remote's catalogue");
        }
        self.first();
    }

    /// The apps in every remote's catalogue, or why there are none.
    fn read(&self) -> Result<Arc<Catalog>, String> {
        let setup = self.computer.setup()?;
        let mut unread = Unread::default();
        let remotes = setup.listed();
        let apps: Vec<App> = remotes
            .flat_map(|remote| self.apps(&setup, remote, &mut unread))
            .collect();
        if apps.is_empty() {
            let why = unread.damaged.or(unread.missing);
            return Err(why.unwrap_or_else(|| t!("flatpak has no remote to get apps from").into()));
        }
        self.has_catalogue.set(true);
        Ok(Arc::new(
            Catalog::new(apps).with_trials(Self::trials(self.flatpak, &setup)),
        ))
    }

    /// The apps in the first catalogue of `remote` that can be read and has
    /// any, in the order its files are looked for in.
    fn apps(&self, setup: &Setup, remote: &Arc<Remote>, unread: &mut Unread) -> Vec<App> {
        for folder in setup.catalogues(remote) {
            // flatpak 1.x writes the compressed one, and older trees still
            // have the other.
            for file in ["appstream.xml.gz", "appstream.xml"] {
                let path = format!("{folder}/{file}");
                let bytes = match self.flatpak.read(&path) {
                    Ok(bytes) => bytes,
                    Err(error) => {
                        unread.missing.get_or_insert(error);
                        continue;
                    }
                };
                let why = match appstream::parse(&bytes[..], &self.language) {
                    Ok(mut components) => {
                        components.retain(appstream::Component::is_app);
                        if !components.is_empty() {
                            let listed = |app| App::listed(app, remote, &folder);
                            return components.into_iter().map(listed).collect();
                        }
                        // A remote may well have nothing but runtimes.
                        t!("there is no app in it").to_owned()
                    }
                    Err(error) => {
                        tracing::warn!(%path, %error, "cannot read a remote's catalogue");
                        error.to_string()
                    }
                };
                unread.damaged.get_or_insert(format!("{path}: {why}"));
            }
        }
        Vec::new()
    }

    /// What came of testing the apps, where flatpak has it.
    fn trials(flatpak: &dyn crate::flatpak::Flatpak, setup: &Setup) -> Option<Trials> {
        Trials::find(setup, "linux", |path| flatpak.read(path))
    }
}
