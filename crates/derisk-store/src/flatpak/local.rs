//! Running flatpak on this computer.

use derisk_words::t;
use std::{ffi::OsString, path::Path, time::Duration};

use derisk_desktop::desktop::DesktopEntry;

use super::{Exported, Failed, Flatpak, Stop, opened::Opened, program::Program};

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

    /// The icon size that is looked for first, in pixels.
    const ICON: u32 = 128;
    /// The most a picture may be, in bytes.
    const MOST: u64 = 16 << 20;
}

impl Flatpak for Local {
    fn run(
        &self,
        args: &[&str],
        stop: &Stop,
        line: &mut dyn FnMut(&str),
    ) -> Result<String, String> {
        let Some(_running) = stop.running() else {
            return Err(t!("Cancelled").into());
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

    fn fetch(&self, address: &str) -> Result<Vec<u8>, String> {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(30)))
            .https_only(true)
            .build()
            .into();
        let answer = agent.get(address).call().map_err(|e| e.to_string())?;
        let body = answer.into_body().into_with_config().limit(Self::MOST);
        body.read_to_vec().map_err(|e| e.to_string())
    }

    fn exported(&self, exports: &str, id: &str) -> Option<Exported> {
        let exports = Path::new(exports);
        let file = format!("{id}.desktop");
        let text = std::fs::read_to_string(exports.join("applications").join(&file)).ok()?;
        let entry = DesktopEntry::parse(&file, &text)?;
        // Flatpak keeps every app's icons in the theme that all others
        // fall back to.
        let (icons, themes) = ([exports.join("icons")], ["hicolor".to_owned()]);
        let icon = derisk_icons::find_in(&entry.icon, Self::ICON, &icons, &[], &themes);
        Some(Exported {
            name: entry.name,
            summary: entry.comment,
            icon: icon.map(|path| path.to_string_lossy().into_owned()),
        })
    }
}
