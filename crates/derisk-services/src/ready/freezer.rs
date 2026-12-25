//! Stopping an app where it is, and letting it go on.

use std::{io, path::PathBuf};

/// The control group of an app's unit. The kernel stops every program in it
/// at once, a machine's processors with them. Written directly rather than
/// through systemd, whose answer an app about to be shown need not wait for.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Freezer(PathBuf);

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
        let folder = PathBuf::from("/sys/fs/cgroup").join(parts[..=unit].join("/"));
        Some(Self(folder.join("cgroup.freeze")))
    }

    /// Stops the unit.
    ///
    /// # Errors
    /// When it is gone.
    pub fn freeze(&self) -> io::Result<()> {
        std::fs::write(&self.0, "1")
    }

    /// Lets it go on.
    ///
    /// # Errors
    /// When it is gone.
    pub fn thaw(&self) -> io::Result<()> {
        std::fs::write(&self.0, "0")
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
            Some(Freezer(
                format!("/sys/fs/cgroup{folder}/{app}/cgroup.freeze").into()
            ))
        );
        assert_eq!(Freezer::parse(own), None);
        assert_eq!(
            Freezer::parse(&format!("{own}/session.slice/derisk.service")),
            None
        );
    }
}
