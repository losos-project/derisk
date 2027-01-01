//! Running flatpak: which browsers it can install, and installing one.

use derisk_words::t;
use std::{
    ffi::OsString,
    process::{Command, Stdio},
    sync::mpsc::{self, Receiver},
};

use derisk_flatpak::{Remote, Setup};

use super::Browser;

/// The program, `flatpak` unless `$DERISK_FLATPAK` names another.
pub(super) struct Flatpak(pub(super) OsString);

impl Default for Flatpak {
    fn default() -> Self {
        Self(derisk_sys::env::var_os("DERISK_FLATPAK").unwrap_or_else(|| "flatpak".into()))
    }
}

impl Flatpak {
    /// Does `work` on a thread of its own, which outlives the screen: what
    /// flatpak has begun it finishes.
    pub(super) fn apart<T: Send + 'static>(
        self,
        work: impl FnOnce(&Self) -> T + Send + 'static,
    ) -> Receiver<T> {
        let (tx, done) = mpsc::channel();
        derisk_sys::thread::detach(move || drop(tx.send(work(&self))));
        done
    }

    /// The browsers it can install. None when it cannot say, as without a
    /// network it could not install them either.
    pub(super) fn browsers(&self) -> Vec<Browser> {
        let setup = self.setup().unwrap_or_default();
        // One by one, so that a remote that is out of reach hides only its
        // own.
        let listed: String = setup
            .listed()
            .filter_map(|remote| {
                let columns = "--columns=application,origin";
                self.run(&["remote-ls", remote.flag(), "--app", columns, &remote.name])
                    .ok()
            })
            .collect();
        Browser::offered(setup.remotes(), &listed)
    }

    /// Installs `app` from `remote`: for everyone, or else for this person
    /// alone.
    pub(super) fn install(&self, remote: &Remote, app: &str) -> Result<(), String> {
        let install = |flag| {
            let install = ["install", flag, "--noninteractive", "-y"];
            self.run(&[install.as_slice(), &[&remote.name, app]].concat())
                .map(drop)
        };
        let Err(error) = install(remote.flag()) else {
            return Ok(());
        };
        if remote.own {
            return Err(error);
        }
        let own = self
            .setup()?
            .own(remote, |key| std::fs::File::open(key).is_ok());
        let own = own.ok_or(error)?;
        if !own.is_empty() {
            self.run(&own.iter().map(String::as_str).collect::<Vec<_>>())?;
        }
        install("--user")
    }

    fn setup(&self) -> Result<Setup, String> {
        Setup::read(|args| self.run(args))
    }

    /// What it prints with `args`. The last thing it says is why it failed.
    fn run(&self, args: &[&str]) -> Result<String, String> {
        let out = Command::new(&self.0)
            .args(args)
            .stdin(Stdio::null())
            .output()
            .map_err(|e| t!("cannot run flatpak: %{error}", error = e))?;
        if out.status.success() {
            return Ok(String::from_utf8_lossy(&out.stdout).into_owned());
        }
        let said = String::from_utf8_lossy(&out.stderr);
        let last = said.lines().rev().map(str::trim).find(|l| !l.is_empty());
        Err(last.map_or_else(
            || t!("flatpak ended with %{status}", status = out.status),
            |line| line.trim_start_matches("error: ").to_owned(),
        ))
    }
}

#[cfg(all(test, unix))]
mod tests;
