//! Stopping an app where it is, making it small, and letting it go on.

use std::{io, path::PathBuf};

/// The control group of an app's unit. The kernel stops every program in it
/// at once, a machine's processors with them. Written directly rather than
/// through systemd, whose answer an app about to be shown need not wait for.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Freezer(PathBuf);

/// How much is compressed at a time, in bytes: little enough that an app
/// opened meanwhile hardly waits.
enum Step {
    Bytes = 32 << 20,
}

impl Freezer {
    /// The one `process` is in, if that is an app's unit and nothing larger.
    #[must_use]
    pub fn of(process: u32) -> Option<Self> {
        Self::parse(&std::fs::read_to_string(format!("/proc/{process}/cgroup")).ok()?)
    }

    fn parse(cgroup: &str) -> Option<Self> {
        let path = cgroup.lines().find_map(|l| l.strip_prefix("0::/"))?;
        let parts: Vec<&str> = path.split('/').collect();
        let app = |part: &&str| part.starts_with("app-") && part.ends_with(".service");
        let unit = parts.iter().position(app)?;
        Some(Self(
            PathBuf::from("/sys/fs/cgroup").join(parts[..=unit].join("/")),
        ))
    }

    /// Stops the unit.
    ///
    /// # Errors
    /// When it is gone.
    pub fn freeze(&self) -> io::Result<()> {
        self.write("cgroup.freeze", "1")
    }

    /// Lets it go on.
    ///
    /// # Errors
    /// When it is gone.
    pub fn thaw(&self) -> io::Result<()> {
        self.write("cgroup.freeze", "0")?;
        // In use, it goes to the disk like everything else when it must.
        let _ = self.write("memory.zswap.writeback", "1");
        Ok(())
    }

    /// Whether the kernel compresses memory here: zswap is on, and there is
    /// a swap device, without which it does nothing.
    #[must_use]
    pub fn squeezes() -> bool {
        let read = |path: &str| std::fs::read_to_string(path).unwrap_or_default();
        read("/sys/module/zswap/parameters/enabled").starts_with('Y')
            && read("/proc/swaps").lines().count() > 1
    }

    /// Compresses the memory of the frozen unit, on a thread of its own, and
    /// stops when it goes on. Nothing goes to the disk: reading that back
    /// would take too long.
    pub fn squeeze(self) {
        std::thread::spawn(move || {
            if self.write("memory.zswap.writeback", "0").is_err() {
                return;
            }
            let step = format!("{} swappiness=200", Step::Bytes as u64);
            for _ in 0..self.memory() / Step::Bytes as u64 {
                if !self.is_frozen() || self.write("memory.reclaim", &step).is_err() {
                    break;
                }
            }
        });
    }

    fn memory(&self) -> u64 {
        self.read("memory.current").parse().unwrap_or_default()
    }

    fn is_frozen(&self) -> bool {
        self.read("cgroup.freeze") == "1"
    }

    fn read(&self, file: &str) -> String {
        let text = std::fs::read_to_string(self.0.join(file)).unwrap_or_default();
        text.trim().to_owned()
    }

    fn write(&self, file: &str, value: &str) -> io::Result<()> {
        std::fs::write(self.0.join(file), value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_freezes_an_apps_unit_whole_and_never_more() {
        let own = "0::/user.slice/user-1000.slice/user@1000.service";
        let app = "app.slice/app-graphical.slice/app-derisk-org.gimp.GIMP@1.service";
        let freezer = Freezer::parse(&format!("{own}/{app}/libpod/container\n"));
        let folder = &own[3..];
        assert_eq!(
            freezer,
            Some(Freezer(format!("/sys/fs/cgroup{folder}/{app}").into()))
        );
        assert_eq!(Freezer::parse(own), None);
        assert_eq!(
            Freezer::parse(&format!("{own}/session.slice/derisk.service")),
            None
        );
    }
}
