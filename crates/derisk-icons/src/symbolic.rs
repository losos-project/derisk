//! What stands in for a symbolic icon no theme has, and the battery's name.

/// What to draw for symbolic icon `name` when no Papirus theme has it: a
/// glyph, or `•` for a name this table lacks.
#[must_use]
pub fn glyph(name: &str) -> &'static str {
    match name {
        "view-app-grid" | "applications-all" => "◆",
        "system-search" => "🔍",
        "go-previous" | "edit-clear" => "⬅",
        "go-next" => "➡",
        "go-up" | "keyboard-shift-filled" => "⬆",
        "go-home" | "user-home" => "🏠",
        "view-dual" => "⊟",
        "view-fullscreen" => "▣",
        "view-refresh" | "system-reboot" => "⟳",
        "video-display" | "user-desktop" => "🖥",
        "go-jump" => "⎆",
        "system-lock-screen" => "🔒",
        "system-suspend" => "🌙",
        "system-hibernate" => "❄",
        "system-log-out" => "🚪",
        "system-shutdown" => "⏻",
        "starred" => "★",
        "view-pin" => "📌",
        "dialog-warning" => "⚠",
        "dialog-error" => "✖",
        "dialog-question" => "❓",
        "object-select" | "emblem-default" => "✔",
        "view-restore" => "🗗",
        "window-maximize" => "🗖",
        "window-minimize" => "🗕",
        "window-close" => "×",
        "open-menu" => "☰",
        "list-add" | "folder-new" => "+",
        "tool-magic" => "✨",
        "input-keyboard" => "⌨",
        "pan-up" => "⏶",
        "pan-down" => "⏷",
        "media-playback-start" => "▶",
        "folder" | "folder-remote" => "🗀",
        "text-x-generic" | "text-x-script" => "🗋",
        "insert-link" => "🔗",
        "folder-documents" => "🗐",
        "go-down" | "folder-download" => "⬇",
        "folder-music" => "🎵",
        "folder-pictures" => "🖼",
        "folder-videos" => "🎞",
        "user-trash" => "🗑",
        "drive-harddisk" | "drive-removable-media" => "🖴",
        "media-optical" => "💿",
        "utilities-terminal" => "▷",
        "computer" => "💻",
        "power-profile-performance" => "⚡",
        "power-profile-balanced" => "◑",
        "power-profile-power-saver" => "🍃",
        n if n.starts_with("battery-") && n.ends_with("-charging") => "⚡",
        n if n.starts_with("battery-") => "▮",
        _ => "•",
    }
}

/// The symbolic battery icon for `percent`, in Papirus's steps of ten.
#[must_use]
pub fn battery(percent: u8, charging: bool) -> String {
    let level = (u32::from(percent.min(100)) + 5) / 10 * 10;
    if charging {
        format!("battery-level-{level}-charging")
    } else {
        format!("battery-level-{level}")
    }
}
