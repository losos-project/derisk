//! How flatpak is set up on this computer, as it says itself.

use std::sync::Arc;

use crate::{
    Remote,
    flatpak::{Flatpak, Stop},
};

/// The remotes flatpak has, and where it keeps its files.
#[derive(Clone, Debug, Default)]
pub(crate) struct Setup {
    arch: String,
    /// The folders of the installations that everyone has.
    shared: Vec<String>,
    /// The folder of this person's.
    own: Option<String>,
    /// In the order flatpak looks through them.
    remotes: Vec<Arc<Remote>>,
}

impl Setup {
    /// What an installation has for the desktop is here in its folder.
    const EXPORTS: &str = "/exports/share";

    /// Asks `flatpak`, unless `stop` is asked.
    ///
    /// # Errors
    /// When flatpak cannot say, in its own words.
    pub(crate) fn read(flatpak: &dyn Flatpak, stop: &Stop) -> Result<Self, String> {
        let ask = |args: &[&str]| flatpak.run(args, stop, &mut |_| {});
        let remotes = ask(&["remotes", Remote::COLUMNS])?;
        let shared: Vec<String> = ask(&["--installations"])?
            .lines()
            .map(|line| line.trim().to_owned())
            .filter(|folder| !folder.is_empty())
            .collect();
        // It names this person's nowhere else than among the folders that
        // the desktop looks for apps in.
        let folders = ask(&["--print-updated-env"])?;
        let own = folders
            .lines()
            .filter_map(|line| line.strip_prefix("XDG_DATA_DIRS="))
            .flat_map(|folders| folders.split(':'))
            .filter_map(|folder| folder.trim_end_matches('/').strip_suffix(Self::EXPORTS))
            .find(|folder| !shared.iter().any(|shared| shared == folder))
            .map(str::to_owned);
        Ok(Self {
            arch: ask(&["--default-arch"])?.trim().to_owned(),
            shared,
            own,
            remotes: Remote::parse(&remotes).map(Arc::new).collect(),
        })
    }

    /// Every remote.
    pub(crate) fn remotes(&self) -> &[Arc<Remote>] {
        &self.remotes
    }

    /// The remotes that list their apps.
    pub(crate) fn listed(&self) -> impl Iterator<Item = &Arc<Remote>> {
        self.remotes.iter().filter(|remote| remote.listed)
    }

    /// The folders of this person's installation, or of those that everyone
    /// has.
    fn folders(&self, own: bool) -> &[String] {
        if own {
            self.own.as_slice()
        } else {
            &self.shared
        }
    }

    /// Where `remote`'s catalogue can be, its icons beside it. An OCI
    /// remote's has no `active` in its path.
    pub(crate) fn catalogues(&self, remote: &Remote) -> impl Iterator<Item = String> {
        let (name, arch) = (&remote.name, &self.arch);
        self.folders(remote.own).iter().flat_map(move |folder| {
            let folder = format!("{folder}/appstream/{name}/{arch}");
            [format!("{folder}/active"), folder]
        })
    }

    /// Where `remote`'s keys can be.
    pub(crate) fn keys(&self, remote: &Remote) -> impl Iterator<Item = String> {
        let folders = self.folders(remote.own).iter();
        folders.map(|folder| format!("{folder}/repo/{}.trustedkeys.gpg", remote.name))
    }

    /// Where the apps of `installation`, as `flatpak list` calls it, put
    /// their names and icons.
    pub(crate) fn exports(&self, installation: &str) -> impl Iterator<Item = String> {
        let folders = self.folders(installation == "user").iter();
        folders.map(|folder| format!("{folder}{}", Self::EXPORTS))
    }

    /// Where the runtime `id` of `branch` keeps its files.
    pub(crate) fn runtimes(&self, id: &str, branch: &str) -> impl Iterator<Item = String> {
        let folders = self.shared.iter().chain(&self.own);
        folders.map(move |folder| {
            let arch = &self.arch;
            format!("{folder}/runtime/{id}/{arch}/{branch}/active/files")
        })
    }
}
