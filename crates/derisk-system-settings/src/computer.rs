//! What the computer is made of, as its kernel and udev say.
//!
//! udev looks the names up as the computer starts, and every account may read
//! them. What neither of them says is left out.

mod device;
mod disks;
mod processor;

use std::path::{Path, PathBuf};

use derisk_nearest::Nearest;
use derisk_sys::fs;

use device::Device;

/// The parts of a computer, by the names their makers gave them.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Computer {
    model: Option<String>,
    processor: Option<String>,
    memory: Option<String>,
    graphics: Vec<String>,
    disks: Vec<String>,
    firmware: Option<String>,
    kernel: Option<String>,
}

impl Computer {
    /// The computer this runs on.
    #[must_use]
    pub fn this() -> Self {
        Self::under(Path::new("/"))
    }

    /// The one whose `/proc`, `/run` and `/sys` are in `root`.
    #[must_use]
    pub fn under(root: &Path) -> Self {
        let board = root.join("sys/class/dmi/id");
        let known = Device::named(root, "+dmi:id");
        let cpuinfo = fs::read_to_string(root.join("proc/cpuinfo")).unwrap_or_default();
        Self {
            model: Self::model_of(&known, &board),
            processor: processor::Processor::read(&cpuinfo),
            memory: Self::memory_of(&known, root),
            graphics: Self::graphics_of(root),
            disks: disks::Disks::names(root),
            firmware: Self::line(&board.join("bios_version")),
            kernel: Self::line(&root.join("proc/sys/kernel/osrelease")),
        }
    }

    /// Who made it, and what they call it.
    #[must_use]
    pub fn model(&self) -> Option<&str> {
        self.model.as_deref()
    }

    /// The processor, and how many threads it runs at once.
    #[must_use]
    pub fn processor(&self) -> Option<&str> {
        self.processor.as_deref()
    }

    /// How much memory is in it.
    #[must_use]
    pub fn memory(&self) -> Option<&str> {
        self.memory.as_deref()
    }

    /// Every graphics card, the one on the processor too.
    #[must_use]
    pub fn graphics(&self) -> &[String] {
        &self.graphics
    }

    /// Every disk that is built in, with its size.
    #[must_use]
    pub fn disks(&self) -> &[String] {
        &self.disks
    }

    /// The version of its firmware.
    #[must_use]
    pub fn firmware(&self) -> Option<&str> {
        self.firmware.as_deref()
    }

    /// The version of the kernel that runs on it.
    #[must_use]
    pub fn kernel(&self) -> Option<&str> {
        self.kernel.as_deref()
    }

    /// The one line in `file`, if it says anything.
    fn line(file: &Path) -> Option<String> {
        let text = fs::read_to_string(file).ok()?;
        Some(text.trim().to_owned()).filter(|line| !Self::says_nothing(line))
    }

    /// Whether `line` is what makers leave where they filled in no name.
    fn says_nothing(line: &str) -> bool {
        matches!(
            line.to_lowercase().as_str(),
            "" | "unknown"
                | "none"
                | "default string"
                | "not specified"
                | "system manufacturer"
                | "system product name"
                | "to be filled by o.e.m."
        )
    }

    /// The names of what is in the directory `dir`, in order.
    fn entries(dir: &Path) -> Vec<PathBuf> {
        let found = fs::read_dir(dir).into_iter().flatten().flatten();
        let mut found: Vec<_> = found.map(|entry| entry.path()).collect();
        found.sort();
        found
    }

    /// udev knows which makers put the name elsewhere, and which put none.
    fn model_of(known: &Device, board: &Path) -> Option<String> {
        let or_file = |said: Option<&str>, file: &str| {
            said.map(|said| Self::spelled(board, said))
                .or_else(|| Self::line(&board.join(file)))
        };
        let maker = or_file(known.maker(), "sys_vendor");
        let model = or_file(known.model(), "product_name");
        Device::together(maker, model)
    }

    /// The name udev has as `said`, as the file it is from spells it: udev
    /// writes `_` for brackets and the like.
    fn spelled(board: &Path, said: &str) -> String {
        let same = |line: &String| {
            line.chars().count() == said.chars().count()
                && line
                    .chars()
                    .zip(said.chars())
                    .all(|(own, udev)| own == udev || udev == '_')
        };
        let mut lines = Self::entries(board)
            .into_iter()
            .filter_map(|file| Self::line(&file));
        lines.find(same).unwrap_or_else(|| said.to_owned())
    }

    /// What the memory modules hold. Without a list of them, what the kernel
    /// has of it, which is a little less.
    fn memory_of(known: &Device, root: &Path) -> Option<String> {
        let kib = known.memory().map(|bytes| bytes / 1024).or_else(|| {
            let text = fs::read_to_string(root.join("proc/meminfo")).ok()?;
            let total = text
                .lines()
                .find_map(|line| line.strip_prefix("MemTotal:"))?;
            total.split_whitespace().next()?.parse().ok()
        })?;
        let kib: f64 = kib.nearest();
        let gib = format!("{:.1}", kib / 1024.0 / 1024.0);
        Some(format!("{} GiB", gib.trim_end_matches(".0")))
    }

    fn graphics_of(root: &Path) -> Vec<String> {
        let devices = Self::entries(&root.join("sys/bus/pci/devices"));
        let cards = devices.iter().filter(|device| {
            // The class of everything that draws.
            Self::line(&device.join("class")).is_some_and(|class| class.starts_with("0x03"))
        });
        let names = cards.filter_map(|card| {
            let place = card.file_name()?.to_str()?;
            Device::named(root, &format!("+pci:{place}")).product()
        });
        names.collect()
    }
}

#[cfg(test)]
mod tests;
