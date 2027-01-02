//! Which program an item is of.

use std::{fs, path::Path};

/// The program behind an item.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Origin {
    /// Its process, or the filter in front of it on the bus.
    process: Option<u32>,
    /// The running Flatpak it is in, if it is in one.
    instance: Option<String>,
}

impl Origin {
    /// What Flatpak puts in the root directory of an app and of its line to
    /// the bus, which neither can change.
    pub(crate) const INFO: &str = ".flatpak-info";

    /// The program that `process` is, or is a part of.
    #[must_use]
    pub fn of(process: Option<u32>) -> Self {
        let info = process.and_then(Self::info);
        let instance = info.and_then(|info| Self::value(&info, "instance-id"));
        Self { process, instance }
    }

    fn info(process: u32) -> Option<String> {
        let root = format!("/proc/{process}/root");
        fs::read_to_string(Path::new(&root).join(Self::INFO)).ok()
    }

    /// The ID of the Flatpak app that `process` is in, if it is in one.
    #[must_use]
    pub fn app(process: u32) -> Option<String> {
        Self::value(&Self::info(process)?, "name")
    }

    /// What `info` has for `key`.
    pub(crate) fn value(info: &str, key: &str) -> Option<String> {
        let mut lines = info.lines();
        lines
            .find_map(|line| line.strip_prefix(key)?.strip_prefix('='))
            .map(str::to_owned)
    }

    /// Whether `process` belongs to it: the same one, or one of the same
    /// running Flatpak.
    #[must_use]
    pub fn owns(&self, process: u32) -> bool {
        self.process == Some(process)
            || self.instance.is_some() && Self::of(Some(process)).instance == self.instance
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_owns_itself_and_nothing_else() {
        let own = std::process::id();
        assert!(Origin::of(Some(own)).owns(own));
        assert!(!Origin::of(Some(own)).owns(1));
        // One nobody knows owns nothing, whatever else is unknown.
        assert!(!Origin::of(None).owns(own));
    }

    #[test]
    fn a_flatpak_is_known_by_its_instance() {
        let info = "[Application]\nname=org.app\n[Instance]\ninstance-id=42\n";
        assert_eq!(Origin::value(info, "instance-id").as_deref(), Some("42"));
        assert_eq!(Origin::value(info, "instance"), None);
        assert_eq!(Origin::value(info, "name").as_deref(), Some("org.app"));
        assert_eq!(Origin::app(std::process::id()), None);
    }
}
