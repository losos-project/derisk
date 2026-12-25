//! What stands in for a symbolic icon no theme has, and the battery's name.

/// What to draw for symbolic icon `name` when no Papirus theme has it: a
/// glyph, or `•` for a name this table lacks.
#[must_use]
pub fn glyph(name: &str) -> &'static str {
    match name {
        "view-app-grid" => "◆",
        "system-search" => "🔍",
        "go-previous" => "⬅",
        "go-next" => "➡",
        "go-up" => "⬆",
        "go-home" => "🏠",
        "view-dual" => "⊟",
        "view-fullscreen" => "▣",
        "view-refresh" => "⟳",
        "video-display" => "🖥",
        "go-jump" => "⎆",
        "system-lock-screen" => "🔒",
        "system-suspend" => "🌙",
        "system-hibernate" => "❄",
        "system-log-out" => "🚪",
        "system-reboot" => "⟳",
        "system-shutdown" => "⏻",
        "starred" => "★",
        "dialog-warning" => "⚠",
        "dialog-error" => "✖",
        "dialog-question" => "❓",
        "object-select" => "✔",
        "view-restore" => "🗗",
        "window-maximize" => "🗖",
        "window-minimize" => "🗕",
        "window-close" => "×",
        "open-menu" => "☰",
        "list-add" => "+",
        "tool-magic" => "✨",
        "input-keyboard" => "⌨",
        "keyboard-shift-filled" => "⬆",
        "edit-clear" => "⬅",
        "pan-up" => "⏶",
        "pan-down" => "⏷",
        "media-playback-start" => "▶",
        "folder" | "folder-remote" => "🗀",
        "text-x-generic" | "text-x-script" => "🗋",
        "insert-link" => "🔗",
        "user-home" => "🏠",
        "user-desktop" => "🖥",
        "folder-documents" => "🗐",
        "folder-download" => "⬇",
        "folder-music" => "🎵",
        "folder-pictures" => "🖼",
        "folder-videos" => "🎞",
        "user-trash" => "🗑",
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
