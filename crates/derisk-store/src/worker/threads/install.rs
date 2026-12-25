//! Installing apps, from Flathub or from a file.

use std::path::Path;

use super::orders::Orders;
use crate::flatpak::{self, REMOTE};

impl Orders<'_> {
    /// Installs `id` for the whole system, which the OS lets its
    /// administrators do without a password. A person flatpak does not let
    /// do that gets it for themselves alone, from the app's own
    /// flatpakref, which needs no remote set up. The whole ref says which
    /// branch: of an app with several, flatpak would ask.
    pub(super) fn install(
        &self,
        id: &str,
        whole: Option<&str>,
        name: &str,
    ) -> Result<String, String> {
        self.stoppable(&format!("Installing {name}"));
        let args = ["install", "--system", "-y", REMOTE, whole.unwrap_or(id)];
        match self.flatpak(&args) {
            Ok(_) => Ok(format!("Installed {name}")),
            Err(error) if Self::refused(&error) => {
                let flatpakref = format!("https://dl.flathub.org/repo/appstream/{id}.flatpakref");
                self.flatpak(&["install", "--user", "-y", &flatpakref])
                    .map(|_| format!("Installed {name} for you"))
            }
            Err(error) => Err(error),
        }
    }

    /// Whether `error` says the system installation is not for this person.
    /// flatpak's helper asks polkit, and answers `Flatpak system operation
    /// Deploy not allowed for user`, or `Authorization error: …` when polkit
    /// did not answer. Without a system remote named flathub it takes the
    /// name for an app's: `No remote refs found for ‘flathub’`.
    fn refused(error: &str) -> bool {
        error.ends_with(" not allowed for user")
            || error.contains("Authorization error: ")
            || error == format!("No remote refs found for ‘{REMOTE}’")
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
