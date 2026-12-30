//! LosOS's `flatpak`, as far as readying an app goes.

use std::{
    io,
    os::unix::net::UnixStream,
    path::{Path, PathBuf},
    thread,
    time::{Duration, SystemTime},
};

use tracing::warn;

/// What opens a Flatpak app, from its desktop file's `Exec`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Launcher {
    /// The app's ID, by which its windows go.
    pub app: String,
    argv: Vec<String>,
}

impl Launcher {
    /// Reads `flatpak run <options> <app> [@@ @@]`. None for anything else,
    /// and for an app that is always opened with arguments of its own: those
    /// may ask it for more than a window. GNOME's `gapplication launch` does
    /// not: LosOS's `flatpak` starts the app for it.
    #[must_use]
    pub fn parse(argv: &[String]) -> Option<Self> {
        let [program, run, rest @ ..] = argv else {
            return None;
        };
        if Path::new(program).file_name()? != "flatpak" || run != "run" {
            return None;
        }
        let at = rest.iter().position(|a| !a.starts_with('-'))?;
        let (options, [app, arguments @ ..]) = rest.split_at(at) else {
            return None;
        };
        let launch = options.iter().any(|o| o == "--command=gapplication")
            && arguments.starts_with(&["launch".to_owned(), app.clone()]);
        let (launch, arguments) = arguments.split_at(if launch { 2 } else { 0 });
        // Flatpak's marks around the files it is opened with: none.
        if arguments.iter().any(|a| !a.starts_with("@@")) {
            return None;
        }
        let options = options.iter().filter(|o| *o != "--file-forwarding");
        Some(Self {
            app: app.clone(),
            argv: [program.clone(), run.clone(), "--ready".into()]
                .into_iter()
                .chain(options.cloned())
                .chain([app.clone()])
                .chain(launch.iter().cloned())
                .collect(),
        })
    }

    /// The command that opens it ahead of time.
    #[must_use]
    pub fn argv(&self) -> &[String] {
        &self.argv
    }

    /// Tells it that its app is shown, which gives the app the network.
    ///
    /// # Errors
    /// When nothing waits there any more.
    pub fn shown(&self) -> io::Result<()> {
        self.tell(&Self::runtime())
    }

    /// The same for one that was only just started: once it listens.
    pub fn shown_soon(self) {
        thread::spawn(move || {
            if !self.tell_soon(&Self::runtime()) {
                warn!(app = self.app, "its network stays held");
            }
        });
    }

    fn runtime() -> PathBuf {
        std::env::var_os("XDG_RUNTIME_DIR")
            .unwrap_or_default()
            .into()
    }

    fn tell(&self, runtime: &Path) -> io::Result<()> {
        let folder = runtime.join("losos-app-machine/waiting");
        UnixStream::connect(folder.join(&self.app)).map(drop)
    }

    /// It listens some hundredths of a second after its start.
    fn tell_soon(&self, runtime: &Path) -> bool {
        (0..100).any(|_| {
            self.tell(runtime).is_ok() || {
                thread::sleep(Duration::from_millis(50));
                false
            }
        })
    }

    /// Whether the app or what it may do changed after `opened`: an update,
    /// or a permission given or taken. What waits then is the old one.
    #[must_use]
    pub fn changed_since(&self, opened: SystemTime) -> bool {
        let own = std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share"));
        let data = [Some(PathBuf::from("/var/lib")), own];
        let installations = data.into_iter().flatten().map(|data| data.join("flatpak"));
        installations.into_iter().any(|at| {
            [
                ".changed",
                "overrides/global",
                &format!("overrides/{}", self.app),
            ]
            .iter()
            .filter_map(|file| std::fs::metadata(at.join(file)).ok()?.modified().ok())
            .any(|changed| changed > opened)
        })
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::net::UnixListener;

    use super::*;

    fn parse(line: &str) -> Option<Launcher> {
        let argv: Vec<String> = line.split(' ').map(str::to_owned).collect();
        Launcher::parse(&argv)
    }

    #[test]
    fn an_apps_launcher_is_asked_to_wait() {
        let launcher = parse(
            "/usr/bin/flatpak run --branch=stable --command=gimp --file-forwarding org.gimp.GIMP @@u @@",
        )
        .unwrap();
        assert_eq!(launcher.app, "org.gimp.GIMP");
        assert_eq!(
            launcher.argv().join(" "),
            "/usr/bin/flatpak run --ready --branch=stable --command=gimp org.gimp.GIMP"
        );
    }

    #[test]
    fn an_app_that_its_launcher_asks_the_bus_for_can_wait() {
        let line = "flatpak run --command=gapplication org.gnome.Weather launch org.gnome.Weather";
        assert_eq!(
            parse(line).unwrap().argv().join(" "),
            line.replace("run", "run --ready")
        );
    }

    #[test]
    fn one_opened_while_it_starts_is_told_once_it_listens() {
        let runtime = std::env::temp_dir().join(format!("derisk-ready-{}", std::process::id()));
        let folder = runtime.join("losos-app-machine/waiting");
        let launcher = parse("flatpak run org.gimp.GIMP").unwrap();
        assert!(launcher.tell(&runtime).is_err());
        let own = runtime.clone();
        let told = thread::spawn(move || launcher.tell_soon(&own));
        std::fs::create_dir_all(&folder).unwrap();
        let waiting = UnixListener::bind(folder.join("org.gimp.GIMP")).unwrap();
        waiting.accept().unwrap();
        assert!(told.join().unwrap());
        std::fs::remove_dir_all(runtime).unwrap();
    }

    #[test]
    fn only_a_plain_start_of_a_flatpak_app_can_wait() {
        assert_eq!(parse("firefox"), None);
        assert_eq!(parse("flatpak update"), None);
        assert_eq!(parse("flatpak run"), None);
        assert_eq!(parse("flatpak run org.gimp.GIMP --new-window"), None);
    }
}
