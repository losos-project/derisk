//! Installing apps, from a remote or from a file.

use derisk_words::t;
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
        self.stoppable(&t!("Installing %{name}", name));
        let args = ["install", remote.flag(), "-y", &remote.name, whole];
        match self.flatpak(&args) {
            Ok(_) => Ok(t!("Installed %{name}", name)),
            Err(error) if !remote.own && Self::refused(&error) => {
                self.own(remote).ok_or(error)??;
                self.flatpak(&["install", "--user", "-y", &remote.name, whole])
                    .map(|_| t!("Installed %{name} for you", name))
            }
            Err(error) => Err(error),
        }
    }

    /// Gives this person `remote`, which everyone has, for themselves, with
    /// the same key. `None` when they have another one with its name.
    fn own(&self, remote: &Remote) -> Option<Result<(), String>> {
        let setup = self.computer.setup().unwrap_or_default();
        let add = setup.own(remote, |key| self.flatpak.read(key).is_ok())?;
        if add.is_empty() {
            return Some(Ok(()));
        }
        let add: Vec<&str> = add.iter().map(String::as_str).collect();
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
            .ok_or_else(|| t!("%{name} is not a .flatpakref or .flatpakrepo file", name))?;
        let verb = if file.repo {
            t!("Adding")
        } else {
            t!("Installing")
        };
        self.stoppable(&format!("{verb} {}", file.title));
        let there = self.flatpak.put(&file.name, &contents)?;
        if file.repo {
            let (add, name) = (["remote-add", "--user", "--if-not-exists"], file.remote());
            self.flatpak(&[add.as_slice(), &["--from", name, &there]].concat())
                .map(|_| t!("Added %{title}", title = file.title))
        } else {
            let install = ["install", "--user", "-y"];
            self.flatpak(&[install.as_slice(), &["--from", &there]].concat())
                .map(|_| t!("Installed %{title}", title = file.title))
        }
    }
}
