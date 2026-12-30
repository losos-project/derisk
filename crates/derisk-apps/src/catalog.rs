//! The list of core apps, and what a launcher shows of each.

mod systems;

use crate::{AppInfo, CALCULATOR, EDITOR, FILES, MACHINES, MONITOR, SETTINGS, STORE, VIEWER};

use self::systems::SYSTEMS;

/// Every core app, in launcher order: derisk's own, then the systems.
pub const APPS: [AppInfo; OWN.len() + SYSTEMS.len()] = {
    let mut apps = [OWN[0]; OWN.len() + SYSTEMS.len()];
    let mut at = 1;
    while at < apps.len() {
        apps[at] = if at < OWN.len() {
            OWN[at]
        } else {
            SYSTEMS[at - OWN.len()]
        };
        at += 1;
    }
    apps
};

/// derisk's own apps.
const OWN: [AppInfo; 8] = [
    AppInfo {
        id: FILES,
        name: "Files",
        summary: "Browse, copy, rename, and trash files",
        icon: "🗀",
        keywords: &["file manager", "folders", "browse", "trash"],
        desktop_file: include_str!("../data/org.derisk.files.desktop"),
    },
    AppInfo {
        id: SETTINGS,
        name: "Settings",
        summary: "Appearance, wallpaper, top bar, shortcuts, input, and power",
        icon: "⚙",
        keywords: &[
            "preferences",
            "theme",
            "accent",
            "keyboard",
            "power",
            "wallpaper",
            "background",
            "shortcuts",
            "privacy",
            "flatpak",
            "permissions",
            "backup",
            "users",
            "accounts",
            "administrator",
            "network",
            "bluetooth",
            "update",
            "release",
            "channel",
        ],
        desktop_file: include_str!("../data/org.derisk.settings.desktop"),
    },
    AppInfo {
        id: EDITOR,
        name: "Text Editor",
        summary: "Edit plain-text files",
        icon: "📝",
        keywords: &["notepad", "text", "code", "write"],
        desktop_file: include_str!("../data/org.derisk.editor.desktop"),
    },
    AppInfo {
        id: VIEWER,
        name: "Image Viewer",
        summary: "Look at screenshots, photos and other pictures",
        icon: "🖼",
        keywords: &["image", "picture", "photo", "screenshot", "gallery", "view"],
        desktop_file: include_str!("../data/org.derisk.viewer.desktop"),
    },
    AppInfo {
        id: MONITOR,
        name: "System Monitor",
        summary: "CPU, memory, and running processes",
        icon: "📈",
        keywords: &["task manager", "processes", "cpu", "memory", "kill"],
        desktop_file: include_str!("../data/org.derisk.monitor.desktop"),
    },
    AppInfo {
        id: CALCULATOR,
        name: "Calculator",
        summary: "Arithmetic and scientific functions",
        icon: "🖩",
        keywords: &["math", "calc", "numbers"],
        desktop_file: include_str!("../data/org.derisk.calculator.desktop"),
    },
    AppInfo {
        id: MACHINES,
        name: "Machines",
        summary: "Make, start and stop the machines apps run in",
        icon: "💻",
        keywords: &[
            "virtual machine",
            "vm",
            "libvirt",
            "qube",
            "sandbox",
            "hypervisor",
        ],
        desktop_file: include_str!("../data/org.derisk.machines.desktop"),
    },
    AppInfo {
        id: STORE,
        name: "Store",
        summary: "Find, install and update apps from Flathub",
        icon: "📦",
        keywords: &[
            "app store",
            "software",
            "flathub",
            "flatpak",
            "install",
            "updates",
            "bazaar",
        ],
        desktop_file: include_str!("../data/org.derisk.store.desktop"),
    },
];
