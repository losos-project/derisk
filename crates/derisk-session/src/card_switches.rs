//! Forgetting which apps were kept off the graphics card. Settings had a
//! switch for each app once, and for a Flatpak app it was an override of
//! Flatpak's, which would stay. A settings file with `graphics.off` in it is
//! from that time: the overrides go, then the line, so that an override set
//! by hand later stays.

use std::{
    env, fs,
    io::{Error, Result},
    path::{Path, PathBuf},
};

use tracing::warn;

/// What the switches left on the computer.
pub(super) struct CardSwitches {
    settings: PathBuf,
    overrides: PathBuf,
}

impl CardSwitches {
    /// Forgets this person's.
    pub(super) fn clear() {
        if let Some(Err(error)) = Self::standard().map(|switches| switches.forget()) {
            warn!("an app may still be kept off the graphics card: {error}");
        }
    }

    /// Where they are, when it is known where this person keeps files.
    fn standard() -> Option<Self> {
        let data = env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|data| data.is_absolute())
            .or_else(|| Some(PathBuf::from(env::var_os("HOME")?).join(".local/share")))?;
        Some(Self {
            settings: derisk_settings_model::default_path()?,
            overrides: data.join("flatpak/overrides"),
        })
    }

    /// Gives every app the graphics card back.
    fn forget(&self) -> Result<()> {
        let Ok(text) = fs::read_to_string(&self.settings) else {
            return Ok(());
        };
        let kept: String = text
            .split_inclusive('\n')
            .filter(|line| !line.trim_start().starts_with("graphics.off"))
            .collect();
        if kept == text {
            return Ok(());
        }
        for file in fs::read_dir(&self.overrides).into_iter().flatten() {
            let file = file?.path();
            let text = fs::read_to_string(&file)?;
            let given = Self::given(&text);
            if given != text {
                Self::replace(&file, &given)?;
            }
        }
        Self::replace(&self.settings, &kept)
    }

    /// The keyfile `text` without `!dri` among its devices.
    fn given(text: &str) -> String {
        let line = |line: &str| {
            let Some(devices) = line.strip_prefix("devices=") else {
                return Some(line.to_owned());
            };
            let devices: String = devices
                .split(';')
                .map(str::trim)
                .filter(|device| !device.is_empty() && *device != "!dri")
                .flat_map(|device| [device, ";"])
                .collect();
            (!devices.is_empty()).then(|| format!("devices={devices}"))
        };
        text.lines()
            .filter_map(line)
            .map(|line| line + "\n")
            .collect()
    }

    /// Writes `text` beside `file`, then over it.
    fn replace(file: &Path, text: &str) -> Result<()> {
        let name = file.file_name().ok_or(Error::other("no file"))?;
        let beside = file.with_file_name(format!(".{}.new", name.to_string_lossy()));
        fs::write(&beside, text)?;
        fs::rename(beside, file)
    }
}

#[cfg(test)]
mod tests;
