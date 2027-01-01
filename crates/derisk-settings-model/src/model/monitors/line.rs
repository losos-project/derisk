//! A monitor as a line of the settings file.

use std::{fmt, str::FromStr};

use super::{MonitorPrefs, MonitorUse, ScreenMode};

impl fmt::Display for ScreenMode {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (hz, part) = (self.refresh_mhz / 1000, self.refresh_mhz % 1000);
        write!(out, "{}x{}@{hz}.{part:03}", self.width, self.height)
    }
}

impl FromStr for ScreenMode {
    type Err = ();

    fn from_str(text: &str) -> Result<Self, ()> {
        let (size, rate) = text.split_once('@').ok_or(())?;
        let (width, height) = size.split_once('x').ok_or(())?;
        let (hz, part) = rate.split_once('.').unwrap_or((rate, "000"));
        let number = |text: &str| text.parse::<u32>().ok().filter(|n| *n < 100_000);
        let length = |text: &str| text.parse().ok().filter(|n| (1..100_000).contains(n));
        let part = number(part).filter(|_| part.len() == 3).ok_or(())?;
        Ok(Self {
            width: length(width).ok_or(())?,
            height: length(height).ok_or(())?,
            refresh_mhz: number(hz).ok_or(())? * 1000 + part,
        })
    }
}

/// `3840x2160@59.997 1920,0 main DEL DELL U2720Q ABC123`, with `-` for a
/// mode or a place nobody chose.
impl fmt::Display for MonitorPrefs {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.mode {
            Some(mode) => write!(out, "{mode} ")?,
            None => out.write_str("- ")?,
        }
        match self.at {
            Some((x, y)) => write!(out, "{x},{y} ")?,
            None => out.write_str("- ")?,
        }
        write!(out, "{} {}", self.used.as_str(), self.name)
    }
}

impl FromStr for MonitorPrefs {
    type Err = ();

    fn from_str(text: &str) -> Result<Self, ()> {
        let mut parts = text.splitn(4, ' ');
        let mut part = || parts.next().filter(|part| !part.is_empty()).ok_or(());
        let mode = Some(part()?).filter(|mode| *mode != "-");
        let at = Some(part()?).filter(|at| *at != "-");
        let place = |at: &str| -> Result<(i32, i32), ()> {
            let (x, y) = at.split_once(',').ok_or(())?;
            let side = |text: &str| text.parse::<i32>().ok().filter(|n| n.abs() < 1_000_000);
            Ok((side(x).ok_or(())?, side(y).ok_or(())?))
        };
        Ok(Self {
            mode: mode.map(str::parse).transpose()?,
            at: at.map(place).transpose()?,
            used: MonitorUse::parse(part()?).ok_or(())?,
            name: part()?.to_owned(),
        })
    }
}
