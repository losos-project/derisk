//! Where the monitors are, and what each of them shows.

mod line;

/// A size and refresh rate of a monitor.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ScreenMode {
    width: i32,
    height: i32,
    refresh_mhz: u32,
}

impl ScreenMode {
    /// A mode of `width` by `height` pixels at a rate in millihertz (60 Hz
    /// is 60 000).
    #[must_use]
    pub fn new((width, height): (i32, i32), refresh_mhz: u32) -> Self {
        Self {
            width,
            height,
            refresh_mhz,
        }
    }

    /// Width and height in pixels.
    #[must_use]
    pub fn size(self) -> (i32, i32) {
        (self.width, self.height)
    }

    /// The refresh rate in millihertz.
    #[must_use]
    pub fn refresh_mhz(self) -> u32 {
        self.refresh_mhz
    }
}

/// What a monitor is for.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum MonitorUse {
    /// The one with the top bar and the overview.
    Main,
    /// More room for windows.
    #[default]
    On,
    /// Turned off.
    Off,
}

/// What was chosen for one monitor, which it gets each time it is plugged
/// in, wherever that is.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct MonitorPrefs {
    name: String,
    mode: Option<ScreenMode>,
    at: Option<(i32, i32)>,
    used: MonitorUse,
}

impl MonitorPrefs {
    /// The monitor `name`, for which nothing was chosen yet: its maker,
    /// model and serial number, or the connector of one that does not say.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Self::default()
        }
    }

    /// Sets the mode; `None` is the one it prefers.
    #[must_use]
    pub fn showing(mut self, mode: Option<ScreenMode>) -> Self {
        self.mode = mode;
        self
    }

    /// Sets where its top-left corner is among the others, in pixels.
    #[must_use]
    pub fn placed(mut self, at: Option<(i32, i32)>) -> Self {
        self.at = at;
        self
    }

    /// Sets what it is for.
    #[must_use]
    pub fn used_as(mut self, used: MonitorUse) -> Self {
        self.used = used;
        self
    }

    /// Which one it is.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The mode, if one was chosen.
    #[must_use]
    pub fn mode(&self) -> Option<ScreenMode> {
        self.mode
    }

    /// Where its top-left corner is, if it was put anywhere.
    #[must_use]
    pub fn place(&self) -> Option<(i32, i32)> {
        self.at
    }

    /// What it is for.
    #[must_use]
    pub fn used(&self) -> MonitorUse {
        self.used
    }
}

/// The monitors. One nothing was chosen for is on, at the mode it prefers
/// and to the right of the others.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Monitors {
    mirrored: bool,
    known: Vec<MonitorPrefs>,
}

impl Monitors {
    /// Whether all of them show the same picture.
    #[must_use]
    pub fn mirrored(&self) -> bool {
        self.mirrored
    }

    /// Sets whether all of them show the same picture.
    pub fn mirror(&mut self, on: bool) {
        self.mirrored = on;
    }

    /// Every monitor something was chosen for, connected or not.
    #[must_use]
    pub fn known(&self) -> &[MonitorPrefs] {
        &self.known
    }

    /// What was chosen for the monitor `name`.
    #[must_use]
    pub fn get(&self, name: &str) -> MonitorPrefs {
        let known = self.known.iter().find(|monitor| monitor.name == name);
        known.cloned().unwrap_or_else(|| MonitorPrefs::new(name))
    }

    /// Remembers what was chosen for a monitor.
    pub fn put(&mut self, monitor: MonitorPrefs) {
        match self.known.iter_mut().find(|m| m.name == monitor.name) {
            Some(known) => *known = monitor,
            None => self.known.push(monitor),
        }
    }

    /// `text` as a name that fits in a line of the settings file.
    #[must_use]
    pub fn name(text: &str) -> String {
        let plain = text.replace(|c: char| c.is_control() || c == '#', " ");
        plain.split_whitespace().collect::<Vec<_>>().join(" ")
    }
}
