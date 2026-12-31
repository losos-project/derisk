//! Links in another system's files, which name files of that system.
//!
//! Linux follows none of them, as `/etc/passwd` in Ubuntu would be this
//! computer's. So where one leads is worked out here, never out of the
//! system's folder.

use std::{
    collections::VecDeque,
    ffi::OsString,
    path::{Component, Path, PathBuf},
};

use derisk_sys::{env, fs};

/// The folder of a system's files.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Root(PathBuf);

impl Root {
    /// The one that `path` is in, if it is in a system's files.
    #[must_use]
    pub fn of(path: &Path) -> Option<Self> {
        let runtime = env::var_os("XDG_RUNTIME_DIR")?;
        Self::below(&Path::new(&runtime).join("losos-router/files"), path)
    }

    /// The one right below `systems` that `path` is in.
    #[must_use]
    pub fn below(systems: &Path, path: &Path) -> Option<Self> {
        match path.strip_prefix(systems).ok()?.components().next()? {
            Component::Normal(name) => Some(Self(systems.join(name))),
            _ => None,
        }
    }

    /// `path`, or what it leads to if it is in a system's files.
    #[must_use]
    pub fn real(path: &Path) -> PathBuf {
        let inside = Self::of(path).and_then(|root| root.follow(path));
        inside.unwrap_or_else(|| path.to_owned())
    }

    /// `path` without any link in it, if it does not lead round in circles.
    #[must_use]
    pub fn follow(&self, path: &Path) -> Option<PathBuf> {
        let mut left = Self::steps(path.strip_prefix(&self.0).ok()?);
        let mut at = self.0.clone();
        // As many as Linux follows.
        let mut links = 40;
        while let Some(step) = left.pop_front() {
            if step == ".." {
                if at != self.0 {
                    at.pop();
                }
                continue;
            }
            let next = at.join(&step);
            let Ok(target) = fs::read_link(&next) else {
                at = next;
                continue;
            };
            links -= 1;
            if links == 0 {
                return None;
            }
            if target.has_root() {
                at.clone_from(&self.0);
            }
            let mut steps = Self::steps(&target);
            steps.append(&mut left);
            left = steps;
        }
        Some(at)
    }

    fn steps(path: &Path) -> VecDeque<OsString> {
        path.components()
            .filter(|step| matches!(step, Component::Normal(_) | Component::ParentDir))
            .map(|step| step.as_os_str().to_owned())
            .collect()
    }
}
