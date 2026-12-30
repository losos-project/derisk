//! Running flatpak on this computer.

use std::ffi::OsString;

use super::{Failed, Flatpak, Stop, opened::Opened, program::Program};

/// flatpak on this computer.
#[derive(Clone, Debug)]
pub struct Local {
    program: OsString,
}

impl Default for Local {
    /// The program `DERISK_FLATPAK` names, or `flatpak`.
    fn default() -> Self {
        let program = derisk_sys::env::var_os("DERISK_FLATPAK");
        Self::at(program.unwrap_or_else(|| "flatpak".into()))
    }
}

impl Local {
    /// The flatpak at `program`.
    pub fn at(program: impl Into<OsString>) -> Self {
        Self {
            program: program.into(),
        }
    }
}

impl Flatpak for Local {
    fn run(
        &self,
        args: &[&str],
        stop: &Stop,
        line: &mut dyn FnMut(&str),
    ) -> Result<String, String> {
        let Some(_running) = stop.running() else {
            return Err("Cancelled".into());
        };
        let ran = Program::start(&self.program, args)?.finish(stop, line);
        ran.map_err(|ended| ended.why)
    }

    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        std::fs::read(path).map_err(|e| format!("{path}: {e}"))
    }

    fn open(&self, id: &str, failed: Failed) -> Result<(), String> {
        let opened = Opened::start(&self.program, id)?;
        std::thread::Builder::new()
            .name("derisk-store-opened".into())
            .spawn(move || opened.watch(failed))
            .map(drop)
            .map_err(|e| e.to_string())
    }

    fn put(&self, name: &str, contents: &[u8]) -> Result<String, String> {
        let dir = std::env::temp_dir().join(format!("derisk-store-{}", std::process::id()));
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let path = dir.join(name);
        std::fs::write(&path, contents).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(path.to_string_lossy().into_owned())
    }

    fn installations(&self) -> Vec<String> {
        // A person without the system remote (a computer set up by hand) may
        // have Flathub for themselves only.
        let mut all = vec!["/var/lib/flatpak".to_owned()];
        if let Ok(home) = derisk_sys::env::var("HOME") {
            let data = derisk_sys::env::var("XDG_DATA_HOME")
                .unwrap_or_else(|_| format!("{home}/.local/share"));
            all.push(format!("{data}/flatpak"));
        }
        all
    }
}
