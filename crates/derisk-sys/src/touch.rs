//! Touchscreens, as the kernel lists them.

use std::{
    collections::BTreeSet,
    ffi::OsString,
    path::{Path, PathBuf},
};

use crate::fs;

/// Whether the computer has a touchscreen, followed while screens come and
/// go. It asks `/sys`, which every program may read, in a sandbox too.
#[derive(Clone, Debug)]
pub struct Touchscreens {
    /// Where the kernel lists the input devices.
    inputs: PathBuf,
    seen: BTreeSet<OsString>,
    connected: bool,
}

impl Touchscreens {
    /// The touchscreens among the devices `inputs` lists.
    #[must_use]
    pub fn at(inputs: impl Into<PathBuf>) -> Self {
        let mut screens = Self {
            inputs: inputs.into(),
            seen: BTreeSet::new(),
            connected: false,
        };
        screens.poll();
        screens
    }

    /// Whether one was connected at the last look.
    #[must_use]
    pub fn connected(&self) -> bool {
        self.connected
    }

    /// Looks again, and says whether the answer changed. It reads about the
    /// devices only when another one is there or one is gone.
    pub fn poll(&mut self) -> bool {
        let before = self.connected;
        let now = Self::list(&self.inputs);
        if now != self.seen {
            let mut devices = now.iter().map(|name| self.inputs.join(name));
            self.connected = devices.any(|device| Trait::is_touchscreen(&device));
            self.seen = now;
        }
        before != self.connected
    }

    /// The devices `inputs` lists: `input3`, but not `event3`, the same one
    /// as programs open it.
    fn list(inputs: &Path) -> BTreeSet<OsString> {
        let entries = fs::read_dir(inputs).into_iter().flatten().flatten();
        let names = entries.map(|entry| entry.file_name());
        names
            .filter(|name| name.as_encoded_bytes().starts_with(b"input"))
            .collect()
    }
}

impl Default for Touchscreens {
    /// This computer's.
    fn default() -> Self {
        Self::at("/sys/class/input")
    }
}

/// What tells a touchscreen from a touchpad, a mouse and a drawing tablet.
/// The names and numbers are the kernel's, in `input-event-codes.h`.
#[derive(Clone, Copy, Debug)]
enum Trait {
    /// `INPUT_PROP_DIRECT`: it points at what is under the finger.
    Direct,
    /// `ABS_MT_POSITION_X`: it follows several fingers.
    Fingers,
    /// `BTN_TOUCH`: it knows when it is touched.
    Touch,
    /// `BTN_TOOL_PEN`: what touches it is a pen.
    Pen,
}

impl Trait {
    fn is_touchscreen(device: &Path) -> bool {
        let has = |what: Self| what.is_in(device);
        has(Self::Direct) && (has(Self::Fingers) || has(Self::Touch) && !has(Self::Pen))
    }

    /// Whether `device` has it: a bit of one of its files, which hold words
    /// of 64 bits in hexadecimal, the last one first.
    fn is_in(self, device: &Path) -> bool {
        let (file, bit) = match self {
            Self::Direct => ("properties", 0x01),
            Self::Fingers => ("capabilities/abs", 0x35),
            Self::Touch => ("capabilities/key", 0x14a),
            Self::Pen => ("capabilities/key", 0x140),
        };
        let words = fs::read_to_string(device.join(file)).unwrap_or_default();
        let word = words.split_whitespace().rev().nth(bit / 64);
        word.and_then(|word| u64::from_str_radix(word, 16).ok())
            .is_some_and(|word| word >> (bit % 64) & 1 == 1)
    }
}
