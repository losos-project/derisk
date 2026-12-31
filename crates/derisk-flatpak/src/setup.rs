//! How flatpak is set up on this computer, as it says itself.

use std::sync::Arc;

use crate::Remote;

/// The remotes flatpak has, and where it keeps its files.
#[derive(Clone, Debug, Default)]
pub struct Setup {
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

    /// Reads what flatpak prints when `ask` runs it.
    ///
    /// # Errors
    /// When flatpak cannot say, in its own words.
    pub fn read(ask: impl Fn(&[&str]) -> Result<String, String>) -> Result<Self, String> {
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
    #[must_use]
    pub fn remotes(&self) -> &[Arc<Remote>] {
        &self.remotes
    }

    /// The remotes that list their apps.
    pub fn listed(&self) -> impl Iterator<Item = &Arc<Remote>> {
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
    pub fn catalogues(&self, remote: &Remote) -> impl Iterator<Item = String> {
        let (name, arch) = (&remote.name, &self.arch);
        self.folders(remote.own).iter().flat_map(move |folder| {
            let folder = format!("{folder}/appstream/{name}/{arch}");
            [format!("{folder}/active"), folder]
        })
    }

    /// Where `remote`'s keys can be.
    fn keys(&self, remote: &Remote) -> impl Iterator<Item = String> {
        let folders = self.folders(remote.own).iter();
        folders.map(|folder| format!("{folder}/repo/{}.trustedkeys.gpg", remote.name))
    }

    /// What to run flatpak with to give this person `remote`, which everyone
    /// has, for themselves, with the same key if it is `readable`. Nothing
    /// when they have it, and `None` when another has its name.
    pub fn own(&self, remote: &Remote, readable: impl Fn(&str) -> bool) -> Option<Vec<String>> {
        let mut remotes = self.remotes.iter();
        if let Some(own) = remotes.find(|own| own.own && own.name == remote.name) {
            return (own.url == remote.url).then(Vec::new);
        }
        let key = self.keys(remote).find(|key| readable(key));
        Some(
            ["remote-add".to_owned(), "--user".to_owned()]
                .into_iter()
                .chain([format!("--title={}", remote.title)])
                .chain(key.map(|key| format!("--gpg-import={key}")))
                .chain([remote.name.clone(), remote.url.clone()])
                .collect(),
        )
    }

    /// Where the apps of `installation`, as `flatpak list` calls it, put
    /// their names and icons.
    pub fn exports(&self, installation: &str) -> impl Iterator<Item = String> {
        let folders = self.folders(installation == "user").iter();
        folders.map(|folder| format!("{folder}{}", Self::EXPORTS))
    }

    /// Where the runtime `id` of `branch` keeps its files.
    pub fn runtimes(&self, id: &str, branch: &str) -> impl Iterator<Item = String> {
        let folders = self.shared.iter().chain(&self.own);
        folders.map(move |folder| {
            let arch = &self.arch;
            format!("{folder}/runtime/{id}/{arch}/{branch}/active/files")
        })
    }
}
