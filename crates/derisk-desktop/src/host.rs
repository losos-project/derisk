//! The computer derisk runs on, also when derisk itself is in a Flatpak.

use std::{
    env,
    path::{Path, PathBuf},
};

/// Where the computer's own programs are.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Host {
    /// Here: derisk is one of them.
    Here,
    /// Outside the Flatpak derisk is in (packaging/flatpak/shell.nix), which
    /// has a program that runs a command there.
    Outside {
        /// That program.
        run: PathBuf,
    },
}

impl Host {
    /// Where they are for this process.
    #[must_use]
    pub fn current() -> Self {
        env::var_os("DERISK_HOST_RUN")
            .filter(|run| !run.is_empty())
            .map_or(Self::Here, |run| Self::Outside { run: run.into() })
    }

    /// Whether derisk is in a Flatpak.
    #[must_use]
    pub const fn is_outside(&self) -> bool {
        matches!(self, Self::Outside { .. })
    }

    /// The command line that runs an app's command on the computer.
    #[must_use]
    pub fn command(&self, mut argv: Vec<String>) -> Vec<String> {
        if let Self::Outside { run } = self
            && !argv.is_empty()
        {
            argv.insert(0, run.to_string_lossy().into_owned());
        }
        argv
    }

    /// Whether the computer has `program`, an absolute path or a name.
    #[must_use]
    pub fn has(&self, program: &str) -> bool {
        #[cfg(unix)]
        let executable = |path: &Path| {
            use std::os::unix::fs::PermissionsExt;
            std::fs::metadata(path)
                .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        };
        // A browser has no programs.
        #[cfg(not(unix))]
        let executable = Path::is_file;
        self.candidates(program).iter().any(|path| executable(path))
    }

    /// Where to look for `program`, an absolute path or a name.
    #[must_use]
    pub fn candidates(&self, program: &str) -> Vec<PathBuf> {
        let named = |dir: PathBuf| dir.join(program);
        match self {
            Self::Here if program.contains('/') => vec![program.into()],
            Self::Here => env::var_os("PATH")
                .map(|path| env::split_paths(&path).map(named).collect())
                .unwrap_or_default(),
            // Flatpak shows the computer's /usr here. A program elsewhere,
            // as in /opt, has the same path inside.
            Self::Outside { .. } => {
                let outside = Path::new("/run/host");
                match program.strip_prefix('/') {
                    Some(path) => vec![outside.join(path), program.into()],
                    None => ["usr/local/bin", "usr/bin"]
                        .map(|dir| named(outside.join(dir)))
                        .to_vec(),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(words: &[&str]) -> Vec<String> {
        words.iter().map(|&word| word.to_owned()).collect()
    }

    #[test]
    fn a_command_runs_outside_the_flatpak() {
        let outside = Host::Outside {
            run: "/app/bin/host-run".into(),
        };
        assert_eq!(
            outside.command(argv(&["firefox", "--new-window"])),
            ["/app/bin/host-run", "firefox", "--new-window"]
        );
        assert_eq!(outside.command(Vec::new()), argv(&[]));
        assert_eq!(Host::Here.command(argv(&["firefox"])), ["firefox"]);
    }

    #[test]
    fn programs_are_looked_for_on_the_computer() {
        let outside = Host::Outside { run: "run".into() };
        assert_eq!(
            outside.candidates("/usr/bin/gimp"),
            [
                Path::new("/run/host/usr/bin/gimp"),
                Path::new("/usr/bin/gimp")
            ]
        );
        assert!(
            outside
                .candidates("gimp")
                .contains(&"/run/host/usr/bin/gimp".into())
        );
        assert_eq!(Host::Here.candidates("/opt/x"), [Path::new("/opt/x")]);
    }
}
