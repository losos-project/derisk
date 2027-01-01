//! Portal permissions, and the `flatpak` commands that read and change them
//! in the permission store.

use derisk_words::t;
use std::{collections::BTreeMap, fmt, process::Command};

use super::App;

/// A portal permission in the permission store.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, PartialOrd, Ord)]
pub enum Portal {
    /// Run in the background.
    Background,
    /// Show notifications.
    Notifications,
    /// The camera, through the camera portal.
    Camera,
    /// The microphone, through the device portal.
    Microphone,
    /// Location, through the location portal.
    Location,
    /// Take screenshots without asking each time.
    Screenshot,
}

impl Portal {
    /// Every portal permission, in display order.
    pub const ALL: [Self; 6] = [
        Self::Camera,
        Self::Microphone,
        Self::Location,
        Self::Background,
        Self::Notifications,
        Self::Screenshot,
    ];

    /// The permission store table and object ID.
    #[must_use]
    pub const fn store(self) -> (&'static str, &'static str) {
        match self {
            Self::Background => ("background", "background"),
            Self::Notifications => ("notifications", "notification"),
            Self::Camera => ("devices", "camera"),
            Self::Microphone => ("devices", "microphone"),
            Self::Location => ("location", "location"),
            Self::Screenshot => ("screenshot", "screenshot"),
        }
    }

    /// What it means, for the Settings app.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Background => t!("Run in the background"),
            Self::Notifications => t!("Notifications"),
            Self::Camera => t!("Camera"),
            Self::Microphone => t!("Microphone"),
            Self::Location => t!("Location"),
            Self::Screenshot => t!("Screenshots without asking"),
        }
    }

    /// The values that grant and deny it. The location portal stores an
    /// accuracy level and a timestamp; the others store yes or no.
    #[must_use]
    pub const fn values(self, allow: bool) -> &'static [&'static str] {
        match (self, allow) {
            (Self::Location, true) => &["EXACT", "0"],
            (Self::Location, false) => &["NONE", "0"],
            (_, true) => &["yes"],
            (_, false) => &["no"],
        }
    }

    /// Reads a stored first value: `Some(true)` granted, `Some(false)`
    /// denied.
    #[must_use]
    pub fn parse(self, value: &str) -> Option<bool> {
        match (self, value) {
            (Self::Location, "NONE") | (_, "no") => Some(false),
            (Self::Location, "EXACT" | "CITY" | "NEIGHBORHOOD" | "STREET" | "COUNTRY")
            | (_, "yes") => Some(true),
            _ => None,
        }
    }
}

/// An error from the `flatpak` command.
#[derive(Debug)]
pub struct CommandError(pub String);

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

fn flatpak(args: &[&str]) -> Result<String, CommandError> {
    let program = derisk_sys::env::var_os("DERISK_FLATPAK").unwrap_or_else(|| "flatpak".into());
    let output = Command::new(&program)
        .args(args)
        .output()
        .map_err(|e| CommandError(format!("{}: {e}", program.to_string_lossy())))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        Err(CommandError(
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        ))
    }
}

/// The portal permissions stored for `app`: granted, denied, or absent
/// (the portal asks the first time).
///
/// # Errors
/// When `flatpak` cannot be run or fails.
pub fn portal_permissions(app: &str) -> Result<BTreeMap<Portal, bool>, CommandError> {
    Ok(parse_permission_show(&flatpak(&["permission-show", app])?))
}

impl App {
    /// Whether the app may make machine code while it runs when nobody has a
    /// say: LosOS's Flatpak lets browsers, and what has Java or Electron.
    /// `None` where Flatpak keeps no app from it, and for the system's own.
    #[must_use]
    pub fn may_compile(&self) -> Option<bool> {
        match flatpak(&["losos-jit", &self.id]).ok()?.trim() {
            "yes" => Some(true),
            "no" => Some(false),
            _ => None,
        }
    }
}

/// Parses `flatpak permission-show` output: tab-separated table, object,
/// app, permissions (comma-separated) and data.
///
/// flatpak prints its `Table Object App ...` header only to a terminal, so
/// output read through a pipe starts with a permission. A header, when
/// there is one, matches no portal and is skipped like any unknown row.
pub fn parse_permission_show(text: &str) -> BTreeMap<Portal, bool> {
    let mut found = BTreeMap::new();
    for line in text.lines() {
        let fields: Vec<&str> = line.split('\t').map(str::trim).collect();
        let [table, object, _app, permissions, ..] = fields[..] else {
            continue;
        };
        let first = permissions.split(',').next().unwrap_or_default().trim();
        if let Some(portal) = Portal::ALL
            .into_iter()
            .find(|p| p.store() == (table, object))
            && let Some(allowed) = portal.parse(first)
        {
            found.insert(portal, allowed);
        }
    }
    found
}

/// Grants or denies a portal permission, or with `None` forgets it so the
/// portal asks again.
///
/// # Errors
/// When `flatpak` cannot be run or fails.
pub fn set_portal(app: &str, portal: Portal, allow: Option<bool>) -> Result<(), CommandError> {
    let args = portal_args(app, portal, allow);
    flatpak(&args.iter().map(String::as_str).collect::<Vec<_>>()).map(drop)
}

/// The arguments of the `flatpak` command line that sets (`Some`) or
/// forgets (`None`) `portal` for `app` in the permission store.
pub fn portal_args(app: &str, portal: Portal, allow: Option<bool>) -> Vec<String> {
    let (table, object) = portal.store();
    let mut args: Vec<String> = match allow {
        Some(_) => vec!["permission-set".into()],
        None => vec!["permission-remove".into()],
    };
    args.extend([table, object, app].map(str::to_owned));
    if let Some(allow) = allow {
        args.extend(portal.values(allow).iter().map(|v| (*v).to_owned()));
    }
    args
}
