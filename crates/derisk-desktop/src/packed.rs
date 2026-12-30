//! derisk's own apps as Flatpaks, which are updated without the image.

use std::{
    env,
    ffi::OsStr,
    fs, io,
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
    /// with it then. None too when the image's copy is the newer one, as it can
    /// be on a slow update channel.
    #[must_use]
    pub fn find(id: &str, arguments: &[String]) -> Option<Self> {
        // The System Monitor would list its own sandbox's processes only.
        let less = id == "org.derisk.monitor" || arguments.iter().any(|a| Self::is_hidden(a));
        if less || Host::current().is_outside() {
            return None;
        }
        let image = env::current_exe().ok()?;
        Self::find_in(Path::new("/var/lib/flatpak"), id, image.parent()?.parent()?)
    }

    /// The time of the commit that what is in `prefix` was built from. None
    /// where the package does not say.
    fn built(prefix: &Path) -> Option<u64> {
        let time = fs::read_to_string(prefix.join("share/derisk/built")).ok()?;
        time.trim().parse().ok()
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

    fn find_in(installation: &Path, id: &str, image: &Path) -> Option<Self> {
        let name = id.strip_prefix("org.derisk.")?;
        let is_plain = |b: u8| b.is_ascii_alphanumeric() || b == b'-';
        let plain = !name.is_empty() && name.bytes().all(is_plain);
        let files = installation
            .join("app")
            .join(id)
            .join("current/active/files");
        let older =
            || matches!((Self::built(&files), Self::built(image)), (Some(a), Some(b)) if a < b);
        (plain && files.is_dir() && !older()).then(|| Self { id: id.to_owned() })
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
mod tests;
