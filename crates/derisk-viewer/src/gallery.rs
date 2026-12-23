//! A folder's pictures and the one that is open.

use std::{
    io,
    path::{Path, PathBuf},
    time::SystemTime,
};

use derisk_sys::fs;

use crate::Kind;

/// Which way to turn from the open picture.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Step {
    /// To the one before it.
    Previous,
    /// To the one after it.
    Next,
    /// To the folder's first.
    First,
    /// To the folder's last.
    Last,
}

/// The pictures of one folder by name, with one of them open.
#[derive(Clone, Debug)]
pub struct Gallery {
    pictures: Vec<PathBuf>,
    at: usize,
}

impl Gallery {
    /// The picture at `path` among those beside it, or a folder's newest;
    /// `None` for a folder without any.
    ///
    /// # Errors
    ///
    /// Returns an error when nothing is at `path` or the folder cannot be
    /// read.
    pub fn open(path: &Path) -> io::Result<Option<Self>> {
        let path = derisk_sys::path::absolute(path)?;
        if fs::metadata(&path)?.is_dir() {
            return Ok(Self::newest(Self::pictures(&path)?));
        }
        // A picture shared on its own can sit in a folder nobody may list.
        let beside = path.parent().map(Self::pictures);
        let mut pictures = beside.and_then(Result::ok).unwrap_or_default();
        if !pictures.contains(&path) {
            // Its name does not say it is a picture, but it was opened as one.
            pictures.push(path.clone());
            pictures.sort_by_cached_key(|picture| Self::key(picture));
        }
        let at = pictures.iter().position(|picture| *picture == path);
        Ok(at.map(|at| Self { pictures, at }))
    }

    /// What to show when no picture was asked for: the newest screenshot
    /// under `home`, or else the newest of its pictures.
    #[must_use]
    pub fn at_home(home: &Path) -> Option<Self> {
        let pictures = home.join("Pictures");
        [pictures.join("Screenshots"), pictures]
            .iter()
            .find_map(|folder| Self::newest(Self::pictures(folder).ok()?))
    }

    /// The open picture.
    #[must_use]
    pub fn current(&self) -> &Path {
        &self.pictures[self.at]
    }

    /// The open picture's place, from one, and how many there are.
    #[must_use]
    pub const fn place(&self) -> (usize, usize) {
        (self.at + 1, self.pictures.len())
    }

    /// Whether there is another picture that way.
    #[must_use]
    pub const fn can(&self, step: Step) -> bool {
        self.target(step) != self.at
    }

    /// Opens the picture that way; whether there was one.
    pub const fn turn(&mut self, step: Step) -> bool {
        let moved = self.can(step);
        self.at = self.target(step);
        moved
    }

    const fn target(&self, step: Step) -> usize {
        let last = self.pictures.len() - 1;
        match step {
            Step::Previous => self.at.saturating_sub(1),
            Step::Next if self.at < last => self.at + 1,
            Step::First => 0,
            Step::Next | Step::Last => last,
        }
    }

    /// `pictures` with the one changed last open.
    fn newest(pictures: Vec<PathBuf>) -> Option<Self> {
        let changed = |path: &PathBuf| {
            let changed = fs::metadata(path).and_then(|metadata| metadata.modified());
            changed.unwrap_or(SystemTime::UNIX_EPOCH)
        };
        let places = pictures.iter().enumerate();
        let (at, _) = places.max_by_key(|(_, path)| changed(path))?;
        Some(Self { pictures, at })
    }

    /// The pictures in `folder` by name, hidden ones left out.
    fn pictures(folder: &Path) -> io::Result<Vec<PathBuf>> {
        let hidden = |path: &Path| {
            let name = path.file_name().map(|name| name.to_string_lossy());
            name.is_some_and(|name| name.starts_with('.'))
        };
        let mut pictures: Vec<PathBuf> = fs::read_dir(folder)?
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| Kind::of(path).is_some() && !hidden(path) && fs::is_file(path))
            .collect();
        pictures.sort_by_cached_key(|picture| Self::key(picture));
        Ok(pictures)
    }

    /// What pictures are sorted by: the name without its extension, so that
    /// `Screenshot (2).png` follows `Screenshot.png`, then the whole name.
    fn key(path: &Path) -> (String, PathBuf) {
        let stem = path.file_stem().unwrap_or_default();
        (stem.to_string_lossy().to_lowercase(), path.to_owned())
    }
}
