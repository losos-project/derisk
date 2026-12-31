//! Where an app sees its files.
//!
//! An app names its icon by a file, and one in a sandbox has files of its own
//! where the computer has others, or none. They are read from the app's own
//! root directory, and a link in there leads nowhere outside it.

use std::{
    fs::{self, File},
    io::Read as _,
    path::{Path, PathBuf},
};

use rustix::fs::{CWD, Mode, OFlags, ResolveFlags};
use zbus::{fdo::DBusProxy, names::UniqueName};

/// An app's files.
pub(super) struct Sandbox {
    /// Its root directory, as the computer sees it.
    root: PathBuf,
    /// The Flatpak app's ID, if it is one.
    app: Option<String>,
}

impl Sandbox {
    /// Icons bigger than this are not read.
    const MOST: u64 = 4 << 20;
    /// What Flatpak puts in the root directory of an app and of its line to
    /// the bus, which neither can change.
    const INFO: &str = ".flatpak-info";

    /// The files of the app that has `name` on the bus.
    pub(super) async fn of(bus: &DBusProxy<'_>, name: &UniqueName<'_>) -> Self {
        let process = bus.get_connection_unix_process_id(name.clone().into());
        let root = match process.await {
            Ok(process) => PathBuf::from(format!("/proc/{process}/root")),
            // Nobody's: only what the app sends itself is shown.
            Err(_) => PathBuf::new(),
        };
        let run = std::env::var_os("XDG_RUNTIME_DIR").unwrap_or_default();
        Self::at(root, Path::new(&run))
    }

    /// The files of the app whose process, or whose line to the bus, has the
    /// root directory `root`. Flatpak notes its apps in `run`.
    fn at(root: PathBuf, run: &Path) -> Self {
        let Ok(info) = fs::read_to_string(root.join(Self::INFO)) else {
            return Self { root, app: None };
        };
        let value = |key: &str| {
            let mut lines = info.lines();
            lines.find_map(|line| line.strip_prefix(key)?.strip_prefix('='))
        };
        // The process on the bus may be the filter in front of it.
        let instance = value("instance-id").and_then(|instance| {
            let notes = run.join(".flatpak").join(instance).join("bwrapinfo.json");
            let notes = fs::read_to_string(notes).ok()?;
            let notes: serde_json::Value = serde_json::from_str(&notes).ok()?;
            let own = PathBuf::from(format!("/proc/{}/root", notes["child-pid"].as_u64()?));
            fs::exists(own.join(Self::INFO)).ok()?.then_some(own)
        });
        Self {
            app: value("name").map(str::to_owned),
            root: instance.unwrap_or(root),
        }
    }

    /// The Flatpak app's ID.
    pub(super) fn app(&self) -> Option<&str> {
        self.app.as_deref()
    }

    /// Reads the file the app has at `path`.
    pub(super) fn read(&self, path: &str) -> Option<Vec<u8>> {
        let folder = OFlags::PATH | OFlags::DIRECTORY | OFlags::CLOEXEC;
        let root = rustix::fs::openat(CWD, &self.root, folder, Mode::empty()).ok()?;
        let file = rustix::fs::openat2(
            root,
            path.trim_start_matches('/'),
            // A pipe under that name keeps nobody waiting.
            OFlags::RDONLY | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC,
            Mode::empty(),
            ResolveFlags::IN_ROOT | ResolveFlags::NO_MAGICLINKS,
        );
        let file = File::from(file.ok()?);
        let about = file.metadata().ok()?;
        if !about.is_file() || about.len() > Self::MOST {
            return None;
        }
        let mut bytes = Vec::new();
        file.take(Self::MOST).read_to_end(&mut bytes).ok()?;
        Some(bytes)
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::symlink;

    use super::*;

    #[test]
    fn an_app_shows_only_its_own_files() {
        let dir = std::env::temp_dir().join(format!("derisk-tray-{}", std::process::id()));
        let root = dir.join("app");
        fs::create_dir_all(&root).unwrap();
        fs::write(dir.join("secret.png"), "the computer's").unwrap();
        fs::write(root.join("icon.png"), "the app's").unwrap();
        symlink(dir.join("secret.png"), root.join("absolute.png")).unwrap();
        symlink("../secret.png", root.join("up.png")).unwrap();
        symlink("/icon.png", root.join("own.png")).unwrap();
        fs::write(root.join(Sandbox::INFO), "[Application]\nname=org.app\n").unwrap();

        let app = Sandbox::at(root, &dir);
        assert_eq!(app.app(), Some("org.app"));
        assert_eq!(app.read("/icon.png").unwrap(), b"the app's");
        assert_eq!(app.read("/own.png").unwrap(), b"the app's");
        for outside in ["/absolute.png", "/up.png", "/../secret.png", "/"] {
            assert_eq!(app.read(outside), None, "{outside}");
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn an_app_nobody_knows_has_no_files() {
        let app = Sandbox::at(PathBuf::new(), Path::new("/nowhere"));
        assert_eq!((app.app(), app.read("/etc/hostname")), (None, None));
    }
}
