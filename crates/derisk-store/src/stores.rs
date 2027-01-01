//! What the store asks of the stores of other systems, through LosOS's
//! `losos-catalogues`: it keeps the lists of those that have one, asks the
//! others, and hands what it downloads to the system the app is for.
//!
//! [`Programs`] is how it is run, and [`Local`] runs it on this computer. On
//! a computer without it the store has the apps of flatpak's remotes alone.

#[cfg(not(target_arch = "wasm32"))]
mod local;

#[cfg(not(target_arch = "wasm32"))]
pub use local::Local;

use derisk_profiles::{Fault, Web};
use image::RgbImage;

use crate::{Source, Themed, flatpak::Stop};

/// The program itself.
pub const CATALOGUES: &str = "losos-catalogues";

/// How a program that failed ended.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Ended {
    /// Its exit code, if it ran and was not killed.
    pub code: Option<i32>,
    /// What went wrong, in its own words.
    pub why: String,
}

impl Ended {
    /// `losos-catalogues`' code for a system that is not set up.
    pub const NOT_SET_UP: i32 = 3;
    /// Its code for an app that only its own store can install.
    pub const OWN_STORE: i32 = 4;
}

impl From<String> for Ended {
    fn from(why: String) -> Self {
        Self { code: None, why }
    }
}

/// The programs LosOS has for other systems' apps, or a test's stand-in for
/// them.
pub trait Programs: Send + Sync {
    /// Runs `program` with `args` until it ends or `stop` is asked, handing
    /// each line it prints to `line` as it comes, and returns them all.
    ///
    /// # Errors
    /// When it fails, does not start, or is ended.
    fn run(
        &self,
        program: &str,
        args: &[&str],
        stop: &Stop,
        line: &mut dyn FnMut(&str),
    ) -> Result<String, Ended>;

    /// Starts `program`, without waiting for it to end.
    ///
    /// # Errors
    /// When it does not start.
    fn start(&self, program: &str, args: &[&str]) -> Result<(), String>;

    /// The bytes of the file at `path`.
    ///
    /// # Errors
    /// When it cannot be read.
    fn read(&self, path: &str) -> Result<Vec<u8>, String>;

    /// The folder of the person's own that programs keep their data in.
    fn data(&self) -> String;

    /// The icon theme's pictures of apps.
    fn themed(&self) -> Themed {
        Themed::default()
    }

    /// The way to developers' websites: through `proxy` when there is one.
    ///
    /// # Errors
    /// When there is none.
    fn web(&self, _: Option<&str>) -> Result<Box<dyn Web>, Fault> {
        Err(Fault::Unreachable("web".into(), "no network".into()))
    }

    /// The picture in `bytes` from a stranger.
    ///
    /// # Errors
    /// When it is none, or cannot be decoded safely.
    fn decode(&self, _: &[u8]) -> Result<RgbImage, String> {
        Err("no decoder".into())
    }
}

/// How `losos-catalogues` reaches the stores.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tor {
    /// Directly.
    Off,
    /// Through Tor, as the person chose.
    On,
    /// Through Tor with everything else, which is not the store's to change.
    Always,
}

impl Tor {
    /// What `losos-catalogues route` prints.
    #[must_use]
    pub fn parse(route: &str) -> Option<Self> {
        match route.trim() {
            "direct" => Some(Self::Off),
            "tor" => Some(Self::On),
            "schizo" => Some(Self::Always),
            _ => None,
        }
    }
}

/// A computer without any of them.
#[derive(Clone, Copy, Debug)]
pub struct Without;

impl Programs for Without {
    fn run(
        &self,
        program: &str,
        _: &[&str],
        _: &Stop,
        _: &mut dyn FnMut(&str),
    ) -> Result<String, Ended> {
        Err(Ended::from(format!("There is no {program}")))
    }

    fn start(&self, program: &str, _: &[&str]) -> Result<(), String> {
        Err(format!("There is no {program}"))
    }

    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        Err(format!("{path}: not here"))
    }

    fn data(&self) -> String {
        String::new()
    }
}

/// Where `losos-catalogues` keeps the list of `source`'s apps.
#[must_use]
pub fn list_path(source: Source) -> String {
    format!("/var/lib/{CATALOGUES}/{}/appstream.xml.gz", source.key())
}
