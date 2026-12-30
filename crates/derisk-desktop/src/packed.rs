//! derisk's own apps as Flatpaks, which are updated without the image.

use std::{
    ffi::OsStr,
    io,
    os::unix::process::CommandExt,
    path::Path,
    process::{Command, ExitStatus},
    time::{Duration, Instant},
};

use crate::host::Host;

/// One of derisk's apps that is installed as a Flatpak for the whole system.
/// Only LosOS's remote can put one of that ID there.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Packed {
    id: String,
}

impl Packed {
    /// The Flatpak of `id`, if it can do all that the image's copy can with
    /// `arguments`. None when derisk is in a Flatpak itself: its apps come
    /// with it then.
    #[must_use]
    pub fn find(id: &str, arguments: &[String]) -> Option<Self> {
        // The System Monitor would list its own sandbox's processes only.
        let less = id == "org.derisk.monitor" || arguments.iter().any(|a| Self::is_hidden(a));
        if less || Host::current().is_outside() {
            return None;
        }
        Self::find_in(Path::new("/var/lib/flatpak"), id)
    }

    /// Whether `argument` is a path in a folder that every Flatpak has of its
    /// own, whatever it may read: the list in flatpak-context.c.
    fn is_hidden(argument: &str) -> bool {
        let path = Path::new(argument);
        let folder = path.strip_prefix("/").ok().and_then(|p| p.iter().next());
        let own = folder.and_then(OsStr::to_str).is_some_and(|folder| {
            matches!(
                folder,
                "app"
                    | "bin"
                    | "boot"
                    | "dev"
                    | "efi"
                    | "etc"
                    | "lib"
                    | "lib32"
                    | "lib64"
                    | "proc"
                    | "root"
                    | "run"
                    | "sbin"
                    | "sys"
                    | "tmp"
                    | "usr"
                    | "var"
            )
        });
        own && !path.starts_with("/run/media")
    }

    fn find_in(installation: &Path, id: &str) -> Option<Self> {
        let name = id.strip_prefix("org.derisk.")?;
        let plain = !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric());
        let files = installation
            .join("app")
            .join(id)
            .join("current/active/files");
        (plain && files.is_dir()).then(|| Self { id: id.to_owned() })
    }

    /// The command with which `derisk` opens it with `arguments`, and the
    /// image's own `program` when it does not start ([`Packed::open`]).
    #[must_use]
    pub fn command(&self, derisk: &Path, program: &[String], arguments: &[String]) -> Vec<String> {
        let derisk = derisk.to_string_lossy().into_owned();
        let own = [derisk, "app".to_owned(), self.id.clone()];
        own.into_iter()
            .chain(program.iter().cloned())
            .chain(["--".to_owned()])
            .chain(arguments.iter().cloned())
            .collect()
    }

    /// Runs what [`Packed::command`] made, without `derisk app`: the ID, the
    /// image's program, `--` and the arguments. Returns the app's status, or
    /// never when the image's program took over.
    ///
    /// # Errors
    ///
    /// When the words are not such a command, or neither program starts.
    pub fn open(words: &[String]) -> io::Result<ExitStatus> {
        let usage = || io::Error::new(io::ErrorKind::InvalidInput, "derisk app ID PROGRAM -- ARGS");
        let (id, words) = words.split_first().ok_or_else(usage)?;
        let end = words.iter().position(|w| w == "--").ok_or_else(usage)?;
        let (program, arguments) = (&words[..end], &words[end + 1..]);
        let (image, fixed) = program.split_first().ok_or_else(usage)?;
        let started = Instant::now();
        let status = Command::new("flatpak")
            .args(["run", "--system", id])
            .args(arguments)
            // Names a file of the image, for an app that is kept off the
            // graphics card. The sandbox has no such file, thus no EGL.
            .env_remove("__EGL_VENDOR_LIBRARY_FILENAMES")
            .status();
        match status {
            Ok(status) if !Self::is_broken(status, started.elapsed()) => Ok(status),
            _ => Err(Command::new(image).args(fixed).args(arguments).exec()),
        }
    }

    /// Whether it never opened: it failed, and at once. One that a signal
    /// ended was running.
    fn is_broken(status: ExitStatus, ran: Duration) -> bool {
        status.code().is_some_and(|code| code != 0) && ran < Duration::from_secs(5)
    }
}

#[cfg(test)]
mod tests {
    use std::{fs, os::unix::process::ExitStatusExt};

    use super::*;

    fn words(words: &str) -> Vec<String> {
        words.split(' ').map(str::to_owned).collect()
    }

    #[test]
    fn only_derisks_own_installed_apps_are_found() {
        let dir = std::env::temp_dir().join(format!("derisk-packed-{}", std::process::id()));
        for id in ["org.derisk.files", "org.gimp.GIMP"] {
            fs::create_dir_all(dir.join("app").join(id).join("current/active/files")).unwrap();
        }
        assert!(Packed::find_in(&dir, "org.derisk.files").is_some());
        assert_eq!(Packed::find_in(&dir, "org.derisk.viewer"), None);
        assert_eq!(Packed::find_in(&dir, "org.gimp.GIMP"), None);
        assert_eq!(Packed::find_in(&dir, "org.derisk."), None);
        assert_eq!(Packed::find_in(&dir, "org.derisk.../files"), None);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_image_opens_what_a_flatpak_cannot_see() {
        for hidden in ["/tmp/shot.png", "/etc/hosts", "/usr", "/run/user/1000/a"] {
            assert!(Packed::is_hidden(hidden), "{hidden}");
        }
        for seen in [
            "/",
            "/home/me/tmp",
            "/run/media/me/STICK",
            "/mnt/a",
            "etc",
            "-e",
        ] {
            assert!(!Packed::is_hidden(seen), "{seen}");
        }
        assert_eq!(Packed::find("org.derisk.monitor", &[]), None);
    }

    #[test]
    fn the_command_names_both_programs() {
        let packed = Packed {
            id: "org.derisk.files".to_owned(),
        };
        let program = words("/bin/derisk-gpui org.derisk.files");
        assert_eq!(
            packed.command(Path::new("/bin/derisk"), &program, &words("/home/me")),
            words("/bin/derisk app org.derisk.files /bin/derisk-gpui org.derisk.files -- /home/me")
        );
    }

    #[test]
    fn the_image_takes_over_only_from_one_that_never_opened() {
        let (soon, late) = (Duration::from_millis(300), Duration::from_mins(1));
        let failed = ExitStatus::from_raw(1 << 8);
        assert!(Packed::is_broken(failed, soon));
        assert!(!Packed::is_broken(failed, late));
        assert!(!Packed::is_broken(ExitStatus::from_raw(0), soon));
        assert!(!Packed::is_broken(ExitStatus::from_raw(15), soon));
    }
}
