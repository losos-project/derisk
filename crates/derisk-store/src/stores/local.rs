//! Running LosOS's programs on this computer.

use std::{
    ffi::OsStr,
    process::{Command, Stdio},
};

use derisk_decode::Decoder;
use derisk_profiles::{Fault, Web, Wire};
use derisk_words::t;
use image::{DynamicImage, RgbImage};

use super::{Ended, Programs};
use crate::{
    Themed,
    flatpak::{Stop, program::Program},
};

/// The programs of this computer.
#[derive(Clone, Copy, Debug)]
pub struct Local;

impl Programs for Local {
    fn run(
        &self,
        program: &str,
        args: &[&str],
        stop: &Stop,
        line: &mut dyn FnMut(&str),
    ) -> Result<String, Ended> {
        let Some(_running) = stop.running() else {
            return Err(Ended::from(t!("Cancelled").to_owned()));
        };
        Program::start(OsStr::new(program), args)?.finish(stop, line)
    }

    fn start(&self, program: &str, args: &[&str]) -> Result<(), String> {
        let mut child = Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| t!("Could not run %{program}: %{error}", program, error = e))?;
        // Waited for, so that it does not stay behind as a zombie.
        std::thread::Builder::new()
            .name("derisk-store-started".into())
            .spawn(move || child.wait())
            .map(drop)
            .map_err(|e| e.to_string())
    }

    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        std::fs::read(path).map_err(|e| format!("{path}: {e}"))
    }

    fn themed(&self) -> Themed {
        Themed::new(derisk_icons::app_icons())
    }

    fn web(&self, proxy: Option<&str>) -> Result<Box<dyn Web>, Fault> {
        Ok(Box::new(Wire::new(proxy)?))
    }

    fn decode(&self, bytes: &[u8]) -> Result<RgbImage, String> {
        Decoder::decode(bytes)
            .map(DynamicImage::into_rgb8)
            .map_err(|error| error.to_string())
    }

    fn data(&self) -> String {
        derisk_sys::env::var("XDG_DATA_HOME")
            .ok()
            .filter(|data| !data.is_empty())
            .or_else(|| {
                let home = derisk_sys::env::var("HOME").ok()?;
                Some(format!("{home}/.local/share"))
            })
            .unwrap_or_default()
    }
}
