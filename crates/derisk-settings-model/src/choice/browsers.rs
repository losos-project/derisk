//! The browsers the screen lists: the installed ones, from their `.desktop`
//! files, then those flatpak can install.

use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    sync::Arc,
};

use derisk_flatpak::Remote;
use derisk_sys::fs;

/// Browsers that the screen offers to install if a remote has them, by
/// Flatpak ID and name. The installed ones come from `.desktop` files.
pub const OFFERED_BROWSERS: &[(&str, &str)] = &[
    ("org.mozilla.firefox", "Firefox"),
    ("org.chromium.Chromium", "Chromium"),
    ("com.brave.Browser", "Brave"),
    ("com.vivaldi.Vivaldi", "Vivaldi"),
    ("io.gitlab.librewolf-community", "LibreWolf"),
    ("org.gnome.Epiphany", "Web"),
    ("com.google.Chrome", "Google Chrome"),
    ("com.microsoft.Edge", "Microsoft Edge"),
    ("net.mullvad.MullvadBrowser", "Mullvad Browser"),
    ("app.zen_browser.zen", "Zen"),
];

/// One browser on the screen.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Browser {
    /// Desktop file ID (`org.mozilla.firefox.desktop`).
    pub id: String,
    /// Its name.
    pub name: String,
    /// Icon name or path, empty if none.
    pub icon: String,
    /// Where flatpak would install it from, when it is not installed.
    pub remote: Option<Arc<Remote>>,
}

impl Browser {
    /// Whether it can be chosen right away.
    #[must_use]
    pub fn installed(&self) -> bool {
        self.remote.is_none()
    }

    /// Those of the [`OFFERED_BROWSERS`] that `remotes` have. `listed` is
    /// what `flatpak remote-ls --columns=application,origin` prints: when
    /// two remotes have one, it is the first's.
    #[must_use]
    pub fn offered(remotes: &[Arc<Remote>], listed: &str) -> Vec<Self> {
        let listed: HashSet<_> = listed.lines().filter_map(|l| l.split_once('\t')).collect();
        let has = |remote: &Remote, id| listed.contains(&(id, remote.name.as_str()));
        OFFERED_BROWSERS
            .iter()
            .filter_map(|&(id, name)| {
                let remote = remotes.iter().find(|remote| has(remote, id))?;
                Some(Self {
                    id: format!("{id}.desktop"),
                    name: name.to_owned(),
                    icon: id.to_owned(),
                    remote: Some(remote.clone()),
                })
            })
            .collect()
    }
}

/// The `applications` directories, user first, as the XDG spec orders them.
pub fn application_dirs() -> Vec<PathBuf> {
    let data_home = derisk_sys::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| derisk_sys::env::var_os("HOME").map(|h| Path::new(&h).join(".local/share")));
    let data_dirs = derisk_sys::env::var("XDG_DATA_DIRS")
        .unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    data_home
        .into_iter()
        .chain(
            data_dirs
                .split(':')
                .filter(|d| !d.is_empty())
                .map(PathBuf::from),
        )
        .map(|dir| dir.join("applications"))
        .collect()
}

/// What a `.desktop` file says about being a browser: its name and icon if
/// it is a visible application that opens `https` links.
pub fn parse_browser(text: &str) -> Option<(String, String)> {
    let (mut name, mut icon, mut https, mut hidden, mut app) = (None, "", false, false, false);
    let mut in_entry = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            in_entry = line == "[Desktop Entry]";
            continue;
        }
        if !in_entry {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        match key.trim() {
            "Name" => name = Some(value.trim()),
            "Icon" => icon = value.trim(),
            "Type" => app = value.trim() == "Application",
            "MimeType" => {
                https = value
                    .split(';')
                    .any(|m| m.trim() == "x-scheme-handler/https");
            }
            "NoDisplay" | "Hidden" => hidden |= value.trim() == "true",
            _ => {}
        }
    }
    (app && https && !hidden)
        .then_some(name)
        .flatten()
        .map(|n| (n.to_owned(), icon.to_owned()))
}

/// The installed browsers in `dirs`, without duplicates. Earlier directories
/// win, as for any lookup.
#[must_use]
pub fn browsers(dirs: &[PathBuf]) -> Vec<Browser> {
    let mut found: Vec<Browser> = Vec::new();
    let mut seen = HashSet::new();
    for dir in dirs {
        let Ok(entries) = fs::read_dir(dir) else {
            continue;
        };
        let mut files: Vec<_> = entries.flatten().map(|e| e.path()).collect();
        files.sort();
        for path in files {
            let Some(id) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if !id.ends_with(".desktop") || !seen.insert(id.to_owned()) {
                continue;
            }
            if let Some((name, icon)) = fs::read_to_string(&path)
                .ok()
                .and_then(|text| parse_browser(&text))
            {
                found.push(Browser {
                    id: id.to_owned(),
                    name,
                    icon,
                    remote: None,
                });
            }
        }
    }
    found
}
