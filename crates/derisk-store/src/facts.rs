//! What flatpak knows of an app that is not installed: how much it takes,
//! what it runs on and what it may do outside its sandbox.

mod permission;

pub use permission::Permission;

use crate::appstream::parse_date;

/// The facts of one app, as its remote has it now.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Facts {
    /// How much there is to download, as `102.6 MB`.
    pub download: String,
    /// How much it takes once installed.
    pub installed: String,
    /// The runtime it needs, as `org.gnome.Platform 51`.
    pub runtime: String,
    /// When this build was made, in seconds since 1970.
    pub updated: Option<i64>,
    /// What it may do, the most first.
    pub permissions: Vec<Permission>,
}

impl Facts {
    /// From what `flatpak remote-info` prints of an app, and what the same
    /// with `--show-metadata` does.
    #[must_use]
    pub fn parse(info: &str, metadata: &str) -> Self {
        let line = |label: &str| {
            let mut lines = info.lines().filter_map(|line| line.split_once(':'));
            let (_, value) = lines.find(|(name, _)| name.trim() == label)?;
            Some(value.trim().to_owned())
        };
        // flatpak 1.18 says "Download Size", those before it "Download".
        let size = |label: &str| {
            let size = line(&format!("{label} Size")).or_else(|| line(label))?;
            Some(Self::size(&size))
        };
        Self {
            download: size("Download").unwrap_or_default(),
            installed: size("Installed").unwrap_or_default(),
            runtime: line("Runtime").map_or_else(String::new, |whole| Self::runtime(&whole)),
            updated: line("Date").and_then(|date| parse_date(&date)),
            permissions: Permission::all(metadata),
        }
    }

    /// flatpak puts a no-break space before the unit, and something else
    /// where the locale has none.
    fn size(size: &str) -> String {
        let end = size.find(|c: char| !c.is_ascii_digit() && !matches!(c, '.' | ','));
        let (number, unit) = size.split_at(end.unwrap_or(size.len()));
        let unit = unit.trim_start_matches(|c: char| !c.is_alphabetic());
        format!("{number} {unit}").trim().to_owned()
    }

    /// `ID/ARCH/BRANCH` without the architecture.
    fn runtime(whole: &str) -> String {
        let mut parts = whole.split('/');
        let id = parts.next().unwrap_or_default();
        format!("{id} {}", parts.nth(1).unwrap_or_default())
            .trim()
            .to_owned()
    }
}
