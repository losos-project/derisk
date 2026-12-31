//! Installing apps, from a remote or from a file.

use std::path::Path;

use super::orders::Orders;
use crate::{Remote, flatpak};

impl Orders<'_> {
    /// Installs the app whose ref is `whole` from `remote`, for everyone
    /// when everyone has the remote, which the OS lets its administrators do
    /// without a password. A person flatpak does not let do that gets it for
    /// themselves alone. The whole ref says which branch: of an app with
    /// several, flatpak would ask.
    pub(super) fn install(
        &self,
        remote: &Remote,
        whole: &str,
        name: &str,
    ) -> Result<String, String> {
        self.stoppable(&format!("Installing {name}"));
        let args = ["install", remote.flag(), "-y", &remote.name, whole];
        match self.flatpak(&args) {
            Ok(_) => Ok(format!("Installed {name}")),
            Err(error) if !remote.own && Self::refused(&error) => {
                self.own(remote).ok_or(error)??;
                self.flatpak(&["install", "--user", "-y", &remote.name, whole])
                    .map(|_| format!("Installed {name} for you"))
            }
            Err(error) => Err(error),
        }
    }

    /// Gives this person `remote`, which everyone has, for themselves, with
    /// the same key. `None` when they have another one with its name.
    fn own(&self, remote: &Remote) -> Option<Result<(), String>> {
        let setup = self.computer.setup().unwrap_or_default();
        let mut remotes = setup.remotes().iter();
        if let Some(own) = remotes.find(|own| own.own && own.name == remote.name) {
            return (own.url == remote.url).then_some(Ok(()));
        }
        let title = format!("--title={}", remote.title);
        let mut add = vec!["remote-add", "--user", &title];
        let mut keys = setup.keys(remote);
        let key = keys.find(|key| self.flatpak.read(key).is_ok());
        let key = key.map(|key| format!("--gpg-import={key}"));
        add.extend(key.as_deref());
        add.extend([remote.name.as_str(), &remote.url]);
        let added = self.flatpak(&add).map(drop);
        Some(added.and_then(|()| self.computer.look_again().map(drop)))
    }

    /// Whether `error` says the system installation is not for this person.
    /// flatpak's helper asks polkit, and answers `Flatpak system operation
    /// Deploy not allowed for user`, or `Authorization error: …` when polkit
    /// did not answer.
    fn refused(error: &str) -> bool {
        error.ends_with(" not allowed for user") || error.contains("Authorization error: ")
    }

    /// Installs from a `.flatpakref` or adds a `.flatpakrepo`'s remote,
    /// for this person alone, from a copy under a name flatpak takes.
    pub(super) fn file(&self, path: &Path) -> Result<String, String> {
        let contents = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let file = flatpak::RefFile::parse(&name, &contents)
            .ok_or_else(|| format!("{name} is not a .flatpakref or .flatpakrepo file"))?;
        let verb = if file.repo { "Adding" } else { "Installing" };
        self.stoppable(&format!("{verb} {}", file.title));
        let there = self.flatpak.put(&file.name, &contents)?;
        if file.repo {
            let (add, name) = (["remote-add", "--user", "--if-not-exists"], file.remote());
            self.flatpak(&[add.as_slice(), &["--from", name, &there]].concat())
                .map(|_| format!("Added {}", file.title))
        } else {
            let install = ["install", "--user", "-y"];
            self.flatpak(&[install.as_slice(), &["--from", &there]].concat())
                .map(|_| format!("Installed {}", file.title))
        }
    }
}
