//! Flatpak app permissions: what each installed app asks for, the user's
//! overrides of it, and its portal permissions.
//!
//! Static permissions come from the app's `metadata` keyfile and are
//! changed the way `flatpak override --user` changes them: by writing
//! `[Context]` keys to `$XDG_DATA_HOME/flatpak/overrides/<app>`, `!x` to
//! take a permission away and `x` to grant one. Writing the file directly
//! needs no `flatpak` binary and lands in the same place, so the flatpak
//! CLI, GNOME Settings and Flatseal all see the same overrides.
//!
//! Portal permissions (camera, location, background, notifications,
//! screenshots) live in xdg-desktop-portal's permission store, which only
//! its D-Bus service writes; they go through `flatpak permission-set`.
//!
//! On LosOS's PCs Flatpak does not run on this computer at all: its apps
//! live in a virtual machine of their own. [`Installation`] is what the
//! Privacy page reads and changes, so the same page works on [`Dirs`] here
//! and, through derisk-machines, on that machine's.

mod app;
mod context;
mod permissions;
mod portal;

use std::{
    io,
    path::{Path, PathBuf},
};

use derisk_sys::fs;

pub use app::App;
pub use context::{Context, Grant, Key};
pub use permissions::{JIT, PERMISSIONS, Permission};
pub use portal::{
    CommandError, Portal, may_compile, parse_permission_show, portal_args, portal_permissions,
    set_portal,
};

/// Where Flatpak keeps apps and overrides.
#[derive(Clone, Debug, PartialEq)]
pub struct Dirs {
    /// The per-user installation, `$XDG_DATA_HOME/flatpak`.
    pub user: PathBuf,
    /// System installations, `/var/lib/flatpak` by default.
    pub system: Vec<PathBuf>,
}

impl Dirs {
    /// The standard places, honoring `$FLATPAK_USER_DIR` and
    /// `$FLATPAK_SYSTEM_DIR`.
    pub fn standard() -> Option<Self> {
        let user = derisk_sys::env::var_os("FLATPAK_USER_DIR")
            .map(PathBuf::from)
            .or_else(|| {
                derisk_sys::env::var_os("XDG_DATA_HOME")
                    .map(PathBuf::from)
                    .filter(|d| d.is_absolute())
                    .or_else(|| {
                        derisk_sys::env::var_os("HOME").map(|h| Path::new(&h).join(".local/share"))
                    })
                    .map(|d| d.join("flatpak"))
            })?;
        let system = derisk_sys::env::var_os("FLATPAK_SYSTEM_DIR")
            .map_or_else(|| PathBuf::from("/var/lib/flatpak"), PathBuf::from);
        Some(Self {
            user,
            system: vec![system],
        })
    }

    /// The user override file for `app` (`global` for every app).
    #[must_use]
    pub fn override_path(&self, app: &str) -> PathBuf {
        self.user.join("overrides").join(app)
    }

    /// Installed apps, user installations first, by name. An app installed
    /// both ways is listed once, as flatpak runs the user's copy.
    #[must_use]
    pub fn apps(&self) -> Vec<App> {
        let mut apps: Vec<App> = Vec::new();
        let roots =
            std::iter::once((&self.user, true)).chain(self.system.iter().map(|s| (s, false)));
        for (root, user) in roots {
            let Ok(entries) = fs::read_dir(root.join("app")) else {
                continue;
            };
            for entry in entries.flatten() {
                let id = entry.file_name().to_string_lossy().into_owned();
                if apps.iter().any(|a| a.id == id) {
                    continue;
                }
                let active = entry.path().join("current/active");
                let Ok(metadata) = fs::read_to_string(active.join("metadata")) else {
                    continue;
                };
                let name = fs::read_to_string(
                    active.join(format!("export/share/applications/{id}.desktop")),
                )
                .ok()
                .and_then(|desktop| {
                    desktop
                        .lines()
                        .find_map(|l| l.strip_prefix("Name=").map(str::to_owned))
                })
                .unwrap_or_else(|| id.clone());
                let overrides = fs::read_to_string(self.override_path(&id)).unwrap_or_default();
                apps.push(App::from_files(id, name, user, &metadata, &overrides));
            }
        }
        apps.sort_by_key(|a| a.name.to_lowercase());
        apps
    }

    /// Writes `app`'s overrides, removing the file when none are left.
    ///
    /// # Errors
    /// When the file cannot be written or removed.
    pub fn save_overrides(&self, app: &str, overrides: &Context) -> io::Result<()> {
        let path = self.override_path(app);
        let old = fs::read_to_string(&path).unwrap_or_default();
        let text = overrides.write_into(&old);
        if text.trim().is_empty() {
            return match fs::remove_file(&path) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
                _ => Ok(()),
            };
        }
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("derisk-tmp");
        fs::write(&tmp, text)?;
        fs::rename(tmp, path)
    }

    /// The overrides every app gets (`flatpak override --user` without an
    /// app).
    #[must_use]
    pub fn global_overrides(&self) -> Context {
        fs::read_to_string(self.override_path("global"))
            .map(|t| Context::parse(&t))
            .unwrap_or_default()
    }
}
