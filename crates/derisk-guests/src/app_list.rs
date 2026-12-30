//! The apps a system has, from the lists its program keeps.
//!
//! Android's is `apps.tsv`, beside the icons the Pixel drew. The others' are
//! the desktop entries LosOS writes for the app grid, `windows.<id>.desktop`,
//! whose icon is a file of the same name.

use std::{
    fs,
    path::{Path, PathBuf},
    time::SystemTime,
};

use crate::{Guest, GuestApp};

/// Where a system's list of apps is.
#[derive(Clone, Debug)]
pub(crate) struct AppList {
    guest: Guest,
    data: PathBuf,
    /// When the list that was read last was written.
    read: Option<SystemTime>,
}

impl AppList {
    /// `guest`'s list under `$XDG_DATA_HOME`, where it keeps one.
    pub fn of(guest: Guest) -> Option<Self> {
        if !guest.has_windows() {
            return None;
        }
        let data = derisk_sys::env::var_os("XDG_DATA_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(|| {
                derisk_sys::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share"))
            })?;
        Some(Self {
            guest,
            data,
            read: None,
        })
    }

    /// `guest`'s apps, when they changed since the last call. macOS's
    /// program tells which system it runs only once it is asked, so the
    /// system may differ from the last call's.
    pub fn news(&mut self, guest: Guest) -> Option<Vec<GuestApp>> {
        if guest != self.guest {
            self.guest = guest;
            self.read = None;
        }
        let written = self.written();
        (written != self.read).then(|| {
            self.read = written;
            self.apps()
        })
    }

    /// When the list was last written; reading it again before it changes
    /// gives nothing new.
    fn written(&self) -> Option<SystemTime> {
        let written = match self.guest {
            Guest::Android => self.data.join("android-app-support/apps.tsv"),
            _ => self.data.join("applications"),
        };
        fs::metadata(written).and_then(|m| m.modified()).ok()
    }

    /// Every app: the person's own first, then the system's, each by name.
    fn apps(&self) -> Vec<GuestApp> {
        let mut apps = match self.guest {
            Guest::Android => {
                let folder = self.data.join("android-app-support");
                let text = fs::read_to_string(folder.join("apps.tsv")).unwrap_or_default();
                Self::pixel(&text, &folder.join("icons"))
            }
            Guest::Windows => self.entries("windows."),
            Guest::PureDarwin => self.entries("puredarwin."),
            Guest::Ubuntu => self.entries("ubuntu."),
            Guest::Fedora => self.entries("fedora."),
            _ => self.entries("macos."),
        };
        apps.sort_by_key(|a| (a.system, a.name.to_lowercase()));
        apps
    }

    /// `apps.tsv`: a line per app, its package, its name and `system` or
    /// `user` between tabs.
    fn pixel(text: &str, icons: &Path) -> Vec<GuestApp> {
        text.lines()
            .filter_map(|line| {
                let mut fields = line.split('\t');
                let id = fields.next()?.trim();
                let name = fields.next()?.trim();
                let system = fields.next()? == "system";
                (!id.is_empty()).then(|| GuestApp {
                    id: id.to_owned(),
                    name: if name.is_empty() { id } else { name }.to_owned(),
                    system,
                    icon: icons.join(format!("{id}.png")),
                })
            })
            .collect()
    }

    fn entries(&self, prefix: &str) -> Vec<GuestApp> {
        let icons = self.data.join("icons/hicolor/128x128/apps");
        fs::read_dir(self.data.join("applications"))
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|file| {
                let file_name = file.file_name();
                let full = file_name.to_str()?.strip_suffix(".desktop")?;
                let id = full.strip_prefix(prefix)?;
                let entry = fs::read_to_string(file.path()).ok()?;
                let name = entry.lines().find_map(|line| line.strip_prefix("Name="))?;
                Some(GuestApp {
                    id: id.to_owned(),
                    name: name.to_owned(),
                    system: false,
                    icon: icons.join(format!("{full}.png")),
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(guest: Guest, folder: &str) -> AppList {
        let data = std::env::temp_dir().join(format!("{folder}-{}", std::process::id()));
        AppList {
            guest,
            data,
            read: None,
        }
    }

    #[test]
    fn lists_installed_apps_before_the_pixels_own() {
        let list = list(Guest::Android, "derisk-guests-pixel");
        let folder = list.data.join("android-app-support");
        fs::create_dir_all(&folder).unwrap();
        fs::write(
            folder.join("apps.tsv"),
            "com.android.chrome\tChrome\tsystem\n\
             org.fdroid.fdroid\tF-Droid\tuser\n\
             com.android.settings\tSettings\tsystem\n\
             broken line\n\
             com.example\t\tuser\n",
        )
        .unwrap();
        let apps = list.apps();
        let names: Vec<&str> = apps.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(names, ["com.example", "F-Droid", "Chrome", "Settings"]);
        assert_eq!(apps[1].icon, folder.join("icons/org.fdroid.fdroid.png"));
        assert!(!apps[1].system && apps[2].system && list.written().is_some());
        fs::remove_dir_all(&list.data).unwrap();
    }

    #[test]
    fn reads_windows_from_its_desktop_entries() {
        let list = list(Guest::Windows, "derisk-guests-windows");
        let folder = list.data.join("applications");
        fs::create_dir_all(&folder).unwrap();
        for (file, name) in [
            ("windows.notepad", "Notepad"),
            ("windows.calc", "Calculator"),
            ("macos.com.apple.TextEdit", "TextEdit"),
            ("puredarwin.org.puredarwin.Calculator", "Calculator"),
            ("org.derisk.windows", "Windows"),
        ] {
            let entry = format!("[Desktop Entry]\nType=Application\nName={name}\n");
            fs::write(folder.join(format!("{file}.desktop")), entry).unwrap();
        }
        let apps = list.apps();
        let ids: Vec<&str> = apps.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(ids, ["calc", "notepad"]);
        assert!(apps[1].icon.ends_with("128x128/apps/windows.notepad.png"));
        fs::remove_dir_all(&list.data).unwrap();
    }

    #[test]
    fn reads_each_linux_system_by_itself() {
        let list = list(Guest::Ubuntu, "derisk-guests-linux");
        let folder = list.data.join("applications");
        fs::create_dir_all(&folder).unwrap();
        for (file, name) in [
            ("ubuntu.foot", "Ubuntu Terminal"),
            ("fedora.foot", "Fedora Terminal"),
        ] {
            let entry = format!("[Desktop Entry]\nType=Application\nName={name}\n");
            fs::write(folder.join(format!("{file}.desktop")), entry).unwrap();
        }
        let ubuntu = list.apps();
        let fedora = AppList {
            guest: Guest::Fedora,
            ..list.clone()
        }
        .apps();
        assert_eq!(
            (ubuntu.len(), ubuntu[0].name.as_str()),
            (1, "Ubuntu Terminal")
        );
        assert_eq!(
            (fedora.len(), fedora[0].name.as_str()),
            (1, "Fedora Terminal")
        );
        fs::remove_dir_all(&list.data).unwrap();
    }

    #[test]
    fn follows_the_system_that_runs_in_macoss_place() {
        let mut list = list(Guest::MacOs, "derisk-guests-in-place");
        let folder = list.data.join("applications");
        fs::create_dir_all(&folder).unwrap();
        let entry = folder.join("puredarwin.org.puredarwin.Calculator.desktop");
        fs::write(entry, "[Desktop Entry]\nName=Calculator\n").unwrap();
        assert_eq!(list.news(Guest::MacOs), Some(vec![]));
        assert_eq!(list.news(Guest::MacOs), None);
        let apps = list.news(Guest::PureDarwin).unwrap();
        assert_eq!(apps[0].id, "org.puredarwin.Calculator");
        assert_eq!(list.news(Guest::PureDarwin), None);
        fs::remove_dir_all(&list.data).unwrap();
    }
}
