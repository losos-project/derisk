//! Running flatpak on this computer.

use std::{
    ffi::OsString,
    io::Read,
    process::{Command, Stdio},
};

use super::{Failed, Flatpak, failure, opened::Opened};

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
    fn run(&self, args: &[&str], line: &mut dyn FnMut(&str)) -> Result<String, String> {
        let mut child = Command::new(&self.program)
            .args(args)
            // Its own words, which the store looks for some of, and which
            // would otherwise be the only ones in another language.
            .env("LANGUAGE", "C")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("Could not run flatpak: {e}"))?;
        let stderr = child.stderr.take();
        // stderr on a thread of its own, so a full pipe on either side
        // never stops flatpak.
        let (output, errors) = std::thread::scope(|scope| {
            let errors = scope.spawn(move || {
                let mut text = String::new();
                if let Some(mut stderr) = stderr {
                    let _ = stderr.read_to_string(&mut text);
                }
                text
            });
            let mut output = String::new();
            if let Some(mut stdout) = child.stdout.take() {
                // Progress is redrawn with carriage returns rather than new
                // lines, so either ends a line.
                let mut chunk = [0; 4096];
                let mut pending = Vec::new();
                while let Ok(read) = stdout.read(&mut chunk) {
                    if read == 0 {
                        break;
                    }
                    for &byte in &chunk[..read] {
                        if byte == b'\r' || byte == b'\n' {
                            let text = String::from_utf8_lossy(&pending);
                            if !text.trim().is_empty() {
                                line(text.trim_end());
                            }
                            pending.clear();
                        } else {
                            pending.push(byte);
                        }
                    }
                    output.push_str(&String::from_utf8_lossy(&chunk[..read]));
                }
            }
            (output, errors.join().unwrap_or_default())
        });
        let status = child.wait().map_err(|e| e.to_string())?;
        if status.success() {
            Ok(output)
        } else {
            Err(failure(&errors, &output))
        }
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
