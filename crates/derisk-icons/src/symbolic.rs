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
        "video-display" | "user-desktop" | "freon-gpu-temperature" | "tv" => "🖥",
        "go-jump" => "⎆",
        "system-lock-screen" | "dialog-password" => "🔒",
        "system-suspend" => "🌙",
        "system-hibernate" => "❄",
        "system-log-out" => "🚪",
        "system-shutdown" => "⏻",
        "starred" | "preferences-desktop-default-applications" => "★",
        "view-pin" => "📌",
        "dialog-warning" => "⚠",
        "dialog-error" => "✖",
        "dialog-question" => "❓",
        "emblem-default" => "✔",
        "view-restore" => "🗗",
        "window-maximize" => "🗖",
        "window-minimize" => "🗕",
        "window-close" => "×",
        "open-menu" | "view-list" => "☰",
        "list-add" | "folder-new" => "+",
        "tool-magic" => "✨",
        "input-keyboard" | "preferences-desktop-keyboard-shortcuts" => "⌨",
        "audio-volume-muted" => "🔇",
        "audio-volume-low" => "🔈",
        "audio-volume-medium" => "🔉",
        "audio-volume-high" => "🔊",
        "audio-input-microphone" => "🎤",
        "display-brightness" | "keyboard-brightness" => "☀",
        "pan-up" => "⏶",
        "pan-down" => "⏷",
        "pan-end" => "⏵",
        "media-playback-start" => "▶",
        "folder" | "folder-remote" => "🗀",
        "text-x-generic" | "text-x-script" => "🗋",
        "insert-link" => "🔗",
        "folder-documents" => "🗐",
        "go-down" | "folder-download" => "⬇",
        "folder-music" => "🎵",
        "folder-pictures" | "preferences-desktop-wallpaper" => "🖼",
        "folder-videos" => "🎞",
        "user-trash" => "🗑",
        "drive-harddisk" | "drive-multidisk" | "drive-removable-media" => "🖴",
        "media-optical" => "💿",
        "utilities-terminal" => "▷",
        "computer" | "laptop" => "💻",
        "power-profile-performance" | "preferences-system-power" => "⚡",
        "power-profile-balanced" | "preferences-color" => "◑",
        "preferences-system-notifications" => "🔔",
        "preferences-system-privacy" => "👁",
        "preferences-system-time" | "alarm" => "⏰",
        "system-users" => "👥",
        "network-wireless" => "📶",
        "bluetooth" => "ᛒ",
        "help-about" => "ℹ",
        "top_bar" => "▔",
        "office-calendar" => "⊞",
        "printer" => "🖨",
        "utilities-system-monitor" => "📈",
        "view-conversation-balloon" => "💬",
        "phone" | "tablet" => "📱",
        "power-profile-power-saver" => "🍃",
        n if n.starts_with("battery-") && n.ends_with("-charging") => "⚡",
        n if n.starts_with("battery-") => "▮",
        n if n.starts_with("distributor-logo-") => "💻",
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
