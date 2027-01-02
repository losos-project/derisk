//! A test in a program of its own, where nothing of the machine is found.

use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
    process::Command,
};

/// A test that must find the same on every machine: an empty home, no
/// programs but those it puts in its home, no services.
pub struct Sealed;

impl Sealed {
    /// Says that this program is the one inside, and where its home is.
    const fn inside() -> &'static str {
        "DERISK_SEALED_HOME"
    }

    /// Does `test`, the test `name`, in a program of its own, with its home.
    ///
    /// # Panics
    ///
    /// Panics when `test` does, with what it said.
    pub fn run(name: &str, test: impl FnOnce(&Path)) {
        if let Some(home) = std::env::var_os(Self::inside()) {
            test(&PathBuf::from(home));
            return;
        }
        let home = std::env::temp_dir().join(format!("derisk-{name}-{}", std::process::id()));
        let done = std::fs::create_dir_all(&home)
            .and_then(|()| std::env::current_exe())
            .and_then(|program| Self::program(&program, name, &home).output());
        let removed = std::fs::remove_dir_all(&home);
        let done = done.unwrap_or_else(|error| panic!("running {name} by itself: {error}"));
        let said = [done.stdout, done.stderr].concat();
        assert!(done.status.success(), "{}", String::from_utf8_lossy(&said));
        assert!(removed.is_ok(), "{} stays: {removed:?}", home.display());
    }

    fn program(program: &Path, name: &str, home: &Path) -> Command {
        let mut command = Command::new(program);
        let nowhere = OsStr::new("unix:path=/nowhere");
        command
            .args([name, "--exact", "--nocapture"])
            .env_clear()
            .env(Self::inside(), home)
            .env("HOME", home)
            .env("PATH", home)
            .env("XDG_DATA_DIRS", home)
            .env("XDG_RUNTIME_DIR", home)
            // The setup's look that is words alone, whatever the day.
            .env("DERISK_LOOK", "redacted")
            .env("DBUS_SESSION_BUS_ADDRESS", nowhere)
            .env("DBUS_SYSTEM_BUS_ADDRESS", nowhere);
        if let Some(libraries) = std::env::var_os("LD_LIBRARY_PATH") {
            command.env("LD_LIBRARY_PATH", libraries);
        }
        command
    }
}
