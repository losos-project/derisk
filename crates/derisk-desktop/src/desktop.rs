//! Installed applications from freedesktop `.desktop` files, with their
//! [Desktop Actions] (such as Firefox's "New Private Window").
//!
//! The command palette lists every app and every action. derisk's own apps
//! ship `.desktop` files too (in `derisk-apps`), so their actions come from
//! the same place.
//!
//! [Desktop Actions]: https://specifications.freedesktop.org/desktop-entry-spec/latest/extra-actions.html
//!
//! ```
//! use derisk_desktop::desktop::DesktopEntry;
//!
//! let entry = DesktopEntry::parse("firefox.desktop", "\
//! [Desktop Entry]
//! Type=Application
//! Name=Firefox
//! Exec=firefox %u
//! Actions=new-private-window;
//!
//! [Desktop Action new-private-window]
//! Name=New Private Window
//! Exec=firefox --private-window %u
//! ").unwrap();
//! assert_eq!(entry.argv(), ["firefox"]);
//! assert_eq!(entry.actions[0].name, "New Private Window");
//! assert_eq!(entry.action_argv("new-private-window").unwrap(), ["firefox", "--private-window"]);
//! ```

mod parse;
mod scan;
mod value;

use std::path::Path;

pub use scan::{application_dirs, scan};
pub use value::exec_argv;

/// The name derisk matches against `OnlyShowIn` and `NotShowIn`.
pub const DESKTOP_NAME: &str = "derisk";

/// One `[Desktop Action <id>]` group.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DesktopAction {
    /// The action ID from the `Actions` key.
    pub id: String,
    /// Display name.
    pub name: String,
    /// The `Exec` line, unparsed.
    pub exec: String,
}

/// An application `.desktop` file.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DesktopEntry {
    /// Desktop file ID, for example `org.mozilla.firefox.desktop`.
    pub id: String,
    /// Display name.
    pub name: String,
    /// `GenericName`, for example "Web Browser".
    pub generic_name: String,
    /// `Comment`.
    pub comment: String,
    /// `Keywords`.
    pub keywords: Vec<String>,
    /// `Icon` (a theme icon name or path), empty if unset.
    pub icon: String,
    /// `StartupWMClass`: the app ID its windows use when that differs from
    /// the desktop file ID, empty if unset.
    pub wm_class: String,
    /// The `Exec` line, unparsed.
    pub exec: String,
    /// Actions in `Actions` order, only those with a group and an `Exec`.
    pub actions: Vec<DesktopAction>,
    /// `NoDisplay`: installed but not meant for menus.
    pub no_display: bool,
    /// `TryExec`: the program the app needs, empty when it names none.
    pub try_exec: String,
    /// `Categories`, main and additional alike.
    pub categories: Vec<String>,
}

/// Categories whose programs want the computer to themselves while they
/// are open: games, and editors for 3D, CAD, video and music. Their
/// windows turn on the OS's focus mode, which holds background work (the
/// OS's docs/focus-mode.md). Not `AudioVideo` alone, which media players
/// carry too.
pub const FOCUS_CATEGORIES: &[&str] = &[
    "Game",
    "3DGraphics",
    "Engineering",
    "AudioVideoEditing",
    "Sequencer",
    "Midi",
];

/// Whether `program`, a `TryExec` value, is an executable file: the path
/// itself when it has a slash, else a file of that name in a `PATH`
/// directory.
fn installed(program: &str) -> bool {
    #[cfg(unix)]
    let executable = |path: &Path| {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    };
    // A browser has no programs.
    #[cfg(not(unix))]
    let executable = Path::is_file;
    if program.contains('/') {
        return executable(Path::new(program));
    }
    std::env::var_os("PATH")
        .is_some_and(|path| std::env::split_paths(&path).any(|dir| executable(&dir.join(program))))
}

impl DesktopEntry {
    /// Whether the app is one of [`FOCUS_CATEGORIES`].
    #[must_use]
    pub fn wants_focus(&self) -> bool {
        self.categories
            .iter()
            .any(|c| FOCUS_CATEGORIES.contains(&c.as_str()))
    }

    /// Whether this system has the program the app needs. One that does
    /// not, as a core app only some systems give a backend to (Android,
    /// which needs the OS's android-app-support), is not listed at all.
    #[must_use]
    pub fn installed(&self) -> bool {
        self.try_exec.is_empty() || installed(&self.try_exec)
    }

    /// The command line that starts the app.
    #[must_use]
    pub fn argv(&self) -> Vec<String> {
        exec_argv(&self.exec, &self.name, &self.icon)
    }

    /// The command line for one of the app's actions.
    #[must_use]
    pub fn action_argv(&self, action: &str) -> Option<Vec<String>> {
        let action = self.actions.iter().find(|a| a.id == action)?;
        Some(exec_argv(&action.exec, &self.name, &self.icon)).filter(|a| !a.is_empty())
    }

    /// Words to search by: generic name, comment and keywords.
    pub fn search_terms(&self) -> String {
        let mut terms = vec![self.generic_name.as_str(), self.id.as_str()];
        terms.extend(self.keywords.iter().map(String::as_str));
        terms.join(" ").to_lowercase()
    }
}

/// Whether `id` is a valid desktop action identifier.
#[must_use]
pub fn is_action_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_try_exec(program: &str) -> String {
        format!(
            "[Desktop Entry]\nType=Application\nName=Android\nExec=derisk launch org.derisk.android\nTryExec={program}\n"
        )
    }

    fn installed(program: &str) -> bool {
        DesktopEntry::parse("a.desktop", &with_try_exec(program))
            .unwrap()
            .installed()
    }

    #[test]
    fn an_app_whose_program_is_missing_is_not_listed() {
        let here = std::env::current_exe().unwrap();
        assert!(installed(&here.display().to_string()));
        assert!(!installed("/nonexistent/android-app-support"));
        assert!(!installed("no-such-program-anywhere"));
    }
}
