//! Installing the browser a person picked.

use std::{
    ffi::OsStr,
    process::{Command, Stdio},
    sync::mpsc::{self, Receiver},
};

/// A browser being installed from Flathub, on a thread of its own. It
/// outlives the screen: flatpak finishes, and the browser is there next
/// time.
#[derive(Debug)]
pub(super) struct Install {
    done: Receiver<Result<(), String>>,
    pub(super) flathub: &'static str,
    /// Whether this is the per-user retry.
    pub(super) user: bool,
}

impl Install {
    /// Starts installing `flathub`: for everyone, or for this `user` alone
    /// from the app's flatpakref, which needs no remote.
    pub(super) fn start(flathub: &'static str, user: bool) -> Self {
        let (tx, done) = mpsc::channel();
        derisk_sys::thread::detach(move || {
            let program =
                derisk_sys::env::var_os("DERISK_FLATPAK").unwrap_or_else(|| "flatpak".into());
            let _ = tx.send(Self::run(&program, flathub, user));
        });
        Self {
            done,
            flathub,
            user,
        }
    }

    /// How it went, once it is over.
    pub(super) fn poll(&self) -> Option<Result<(), String>> {
        self.done.try_recv().ok()
    }

    /// Runs flatpak to its end. The last thing it says is why it failed.
    fn run(program: &OsStr, flathub: &str, user: bool) -> Result<(), String> {
        let mut command = Command::new(program);
        command.args(["install", "--noninteractive", "-y"]);
        if user {
            command.arg("--user").arg(format!(
                "https://dl.flathub.org/repo/appstream/{flathub}.flatpakref"
            ));
        } else {
            command.args(["flathub", flathub]);
        }
        let out = command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .output()
            .map_err(|e| format!("cannot run flatpak: {e}"))?;
        if out.status.success() {
            return Ok(());
        }
        let said = String::from_utf8_lossy(&out.stderr);
        let last = said.lines().rev().map(str::trim).find(|l| !l.is_empty());
        Err(last.map_or_else(
            || format!("flatpak ended with {}", out.status),
            |line| line.trim_start_matches("error: ").to_owned(),
        ))
    }
}

#[cfg(all(test, unix))]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn a_failed_install_says_why() {
        let program =
            std::env::temp_dir().join(format!("derisk-choice-flatpak-{}", std::process::id()));
        let script = "#!/bin/sh\necho Installing\necho 'Warning: slow' >&2\n\
                      echo \"error: No room for $4 $5\" >&2\nexit 1\n";
        // A program still open for writing can't be run, and another test
        // that starts a process hands it our open files for a moment. So
        // only `install` ever opens this one for writing.
        let source = program.with_extension("sh");
        fs::write(&source, script).unwrap();
        let copied = Command::new("install")
            .args(["-m", "755"])
            .args([&source, &program])
            .status()
            .unwrap();
        assert!(copied.success());
        fs::remove_file(&source).unwrap();
        assert_eq!(
            Install::run(program.as_os_str(), "org.example.Browser", false),
            Err("No room for flathub org.example.Browser".into())
        );
        fs::remove_file(&program).unwrap();
        assert!(
            Install::run(program.as_os_str(), "org.example.Browser", true)
                .unwrap_err()
                .starts_with("cannot run flatpak")
        );
    }
}
