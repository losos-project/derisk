//! What an app may do outside its sandbox, from its Flatpak metadata.

use derisk_words::t;

/// One such thing. What nearly every app has, such as drawing windows or
/// using the graphics card, is not among them.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Permission {
    /// Run programs outside the sandbox (`org.freedesktop.Flatpak`).
    Escape,
    /// Change all of the person's files.
    AllFiles,
    /// Read them.
    ReadAllFiles,
    /// Use some folders.
    SomeFiles,
    /// See and control other X11 apps.
    X11,
    /// Use every device.
    Devices,
    /// Use game controllers and other input devices.
    Input,
    /// Run virtual machines.
    Machines,
    /// Talk to every program of the session.
    SessionBus,
    /// Talk to every service of the computer.
    SystemBus,
    /// Read saved passwords.
    Passwords,
    /// Use the person's SSH or GPG keys, or their smart cards.
    Keys,
    /// Use the network.
    Network,
    /// Play and record sound.
    Sound,
    /// Print.
    Printing,
}

impl Permission {
    /// What it is, in words.
    #[must_use]
    pub fn words(self) -> &'static str {
        match self {
            Self::Escape => t!("Run programs outside its sandbox"),
            Self::AllFiles => t!("Read and change all your files"),
            Self::ReadAllFiles => t!("Read all your files"),
            Self::SomeFiles => t!("Use some of your folders"),
            Self::X11 => t!("See and control other X11 apps"),
            Self::Devices => t!("Use all devices, such as cameras and controllers"),
            Self::Input => t!("Use input devices, such as controllers"),
            Self::Machines => t!("Run virtual machines"),
            Self::SessionBus => t!("Talk to all your running apps"),
            Self::SystemBus => t!("Talk to all system services"),
            Self::Passwords => t!("Use your saved passwords"),
            Self::Keys => t!("Use your SSH keys, GPG keys or smart cards"),
            Self::Network => t!("Use the network"),
            Self::Sound => t!("Play and record sound"),
            Self::Printing => t!("Print"),
        }
    }

    /// All that `metadata`, a Flatpak's keyfile, asks for, the most first.
    #[must_use]
    pub fn all(metadata: &str) -> Vec<Self> {
        let mut group = "";
        let mut all = Vec::new();
        for line in metadata.lines().map(str::trim) {
            if let Some(name) = line.strip_prefix('[') {
                group = name.trim_end_matches(']');
            } else if let Some((key, value)) = line.split_once('=') {
                all.extend(match group {
                    "Context" => Self::context(key, value),
                    "Session Bus Policy" => Self::name(key, value).into_iter().collect(),
                    _ => Vec::new(),
                });
            }
        }
        all.sort_unstable();
        all.dedup();
        if all.contains(&Self::AllFiles) {
            all.retain(|one| !matches!(one, Self::ReadAllFiles | Self::SomeFiles));
        }
        if all.contains(&Self::Devices) {
            all.retain(|one| !matches!(one, Self::Input | Self::Machines));
        }
        all
    }

    fn context(key: &str, value: &str) -> Vec<Self> {
        let values = value.split(';').filter(|value| !value.is_empty());
        let one: fn(&str) -> Option<Self> = match key {
            "shared" => |value| (value == "network").then_some(Self::Network),
            "sockets" => Self::socket,
            "devices" => Self::device,
            "filesystems" => Self::folder,
            _ => return Vec::new(),
        };
        values.filter_map(one).collect()
    }

    fn socket(socket: &str) -> Option<Self> {
        Some(match socket {
            "x11" => Self::X11,
            "pulseaudio" => Self::Sound,
            "session-bus" => Self::SessionBus,
            "system-bus" => Self::SystemBus,
            "ssh-auth" | "gpg-agent" | "pcsc" => Self::Keys,
            "cups" => Self::Printing,
            _ => return None,
        })
    }

    fn device(device: &str) -> Option<Self> {
        Some(match device {
            "all" => Self::Devices,
            "input" => Self::Input,
            "kvm" => Self::Machines,
            _ => return None,
        })
    }

    /// `FOLDER` or `FOLDER:ro`. One with `!` is taken away again. What is
    /// under `/run` or `/tmp`, but for drives, and the look other apps have
    /// are no files of the person's.
    fn folder(folder: &str) -> Option<Self> {
        let (path, how) = folder.split_once(':').unwrap_or((folder, ""));
        match path {
            "host" | "home" | "/" | "~" | "/home" if how == "ro" => Some(Self::ReadAllFiles),
            "host" | "home" | "/" | "~" | "/home" => Some(Self::AllFiles),
            _ if path.starts_with("/run/media") => Some(Self::SomeFiles),
            _ => {
                let others = ["!", "xdg-run", "host-", "/run", "/tmp", "xdg-config/gtk-"];
                let other = others.iter().any(|start| path.starts_with(start));
                (!other && path != "xdg-config/kdeglobals").then_some(Self::SomeFiles)
            }
        }
    }

    /// A name on the session's bus, and what may be done with it.
    fn name(name: &str, policy: &str) -> Option<Self> {
        if !matches!(policy, "talk" | "own") {
            return None;
        }
        match name {
            "org.freedesktop.Flatpak" | "org.freedesktop.Flatpak.*" => Some(Self::Escape),
            "org.freedesktop.secrets" | "org.gnome.keyring" => Some(Self::Passwords),
            _ if name.starts_with("org.kde.kwalletd") => Some(Self::Passwords),
            _ => None,
        }
    }
}
