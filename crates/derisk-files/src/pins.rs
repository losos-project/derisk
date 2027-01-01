//! The folders the person pinned to the sidebar.
//!
//! They are GTK's bookmarks, one address a line with a name after it, so the
//! file dialogs of GTK apps show the same ones.

use derisk_words::t;
use std::{
    io,
    path::{Path, PathBuf},
};

use derisk_sys::{env, fs};

use crate::{Browser, FilesApp, fs_ops::Percent};

/// The bookmarks, as they are in their file.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Pins {
    file: Option<PathBuf>,
    lines: Vec<String>,
}

impl Pins {
    /// The person's.
    #[must_use]
    pub fn load() -> Self {
        let config = env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|dir| dir.is_absolute())
            .or_else(|| env::var_os("HOME").map(|home| Path::new(&home).join(".config")));
        config.map_or_else(Self::default, |config| {
            Self::at(config.join("gtk-3.0/bookmarks"))
        })
    }

    /// Those in `file`, which need not be there yet.
    #[must_use]
    pub fn at(file: PathBuf) -> Self {
        let text = fs::read_to_string(&file).unwrap_or_default();
        Self {
            file: Some(file),
            lines: text.lines().map(str::to_owned).collect(),
        }
    }

    /// The folders with their names, in the order they were pinned in.
    /// Bookmarks of other kinds, such as a server's, stay in the file only.
    pub fn folders(&self) -> impl Iterator<Item = (String, PathBuf)> {
        self.lines.iter().filter_map(|line| {
            let path = Self::path(line)?;
            let name = line
                .split_once(' ')
                .map(|(_, name)| name.trim().to_owned())
                .filter(|name| !name.is_empty())
                .or_else(|| Some(path.file_name()?.to_string_lossy().into_owned()))
                .unwrap_or_else(|| path.display().to_string());
            Some((name, path))
        })
    }

    fn path(line: &str) -> Option<PathBuf> {
        let address = line.split(' ').next()?;
        let path = Percent::decode(address.strip_prefix("file://")?)?;
        path.is_absolute().then_some(path)
    }

    /// Whether `folder` is pinned.
    #[must_use]
    pub fn hold(&self, folder: &Path) -> bool {
        self.folders().any(|(_, path)| path == folder)
    }

    /// Pins `folder`, or takes it off if it is pinned.
    ///
    /// # Errors
    /// When the bookmarks cannot be written.
    pub fn toggle(&mut self, folder: &Path) -> io::Result<()> {
        let pinned = self.hold(folder);
        let file = self
            .file
            .clone()
            .ok_or_else(|| io::Error::other(t!("there is no home folder")))?;
        // As they are now: another app may have written some since.
        let mut now = Self::at(file.clone());
        now.lines
            .retain(|line| Self::path(line).as_deref() != Some(folder));
        if !pinned {
            now.lines
                .push(format!("file://{}", Percent::encode(folder)));
        }
        if let Some(dir) = file.parent() {
            fs::create_dir_all(dir)?;
        }
        let partial = file.with_extension("new");
        // Each line ends with a newline, the last one too.
        let mut lines = now.lines.clone();
        lines.push(String::new());
        let text = lines.join("\n");
        fs::write(&partial, text)?;
        fs::rename(&partial, &file)?;
        *self = now;
        Ok(())
    }
}

impl FilesApp {
    /// The open folder, if it can be pinned. A place or a drive is in the
    /// sidebar already, and a system's folders are there only while it runs.
    #[must_use]
    pub fn pinnable(&self) -> Option<&Path> {
        let cwd = self.browser.as_ref()?.cwd();
        let listed = self.places().any(|(_, _, place)| place == cwd)
            || self.drives.iter().any(|drive| drive.path == cwd)
            || self.systems.iter().any(|system| system.holds(cwd));
        (!listed).then_some(cwd)
    }

    /// Looks whether another app changed the bookmarks. Whether it did.
    pub fn look_for_pins(&mut self) -> bool {
        let Some(file) = self.pins.file.clone() else {
            return false;
        };
        let now = Pins::at(file);
        let changed = now != self.pins;
        self.pins = now;
        changed
    }

    /// Pins the open folder to the sidebar, or takes it off.
    pub fn toggle_pin(&mut self) {
        let cwd = self.browser.as_ref().map(Browser::cwd);
        let pinned = cwd.filter(|cwd| self.pins.hold(cwd));
        let Some(folder) = pinned.or_else(|| self.pinnable()).map(Path::to_owned) else {
            return;
        };
        let result = self.pins.toggle(&folder);
        self.report(result.map(|()| None));
    }
}
