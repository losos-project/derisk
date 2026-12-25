//! The tools for apps, windows and workspaces.

use serde_json::{Value, json};
use tinycode::provider::ToolSpec;

use super::tool;

/// The argument that names a window.
fn window() -> Value {
    json!({"type": "integer", "description": "Window ID from get_desktop"})
}

/// Looking at the desktop and opening apps.
pub(super) fn app_tools() -> Vec<ToolSpec> {
    vec![
        tool(
            "get_desktop",
            "List the open windows (ID, app, title, focus) on each workspace.",
            &json!({}),
            &[],
        ),
        tool(
            "list_apps",
            "List the installed apps with the ID to open each by.",
            &json!({}),
            &[],
        ),
        tool(
            "open_app",
            "Open an app and wait for its window. Returns the new window's ID.",
            &json!({"app": {"type": "string", "description": "App ID from list_apps, or its name"}}),
            &["app"],
        ),
    ]
}

/// Moving windows about.
pub(super) fn window_tools() -> Vec<ToolSpec> {
    vec![
        tool(
            "close_window",
            "Close a window.",
            &json!({"window": window()}),
            &["window"],
        ),
        tool(
            "focus_window",
            "Bring a window to the front, switching workspace if needed.",
            &json!({"window": {"type": "integer"}}),
            &["window"],
        ),
        tool(
            "snap_window",
            "Snap a window to part of the screen, or fill it.",
            &json!({"zone": {"type": "string", "enum": ["left", "right", "top_left", "top_right", "bottom_left", "bottom_right", "maximize"]}, "window": window()}),
            &["window", "zone"],
        ),
        tool(
            "minimize_window",
            "Minimize a window.",
            &json!({"window": window()}),
            &["window"],
        ),
        tool(
            "move_window_to_workspace",
            "Move a window to another workspace. One past the last opens a new one.",
            &json!({"workspace": {"type": "integer"}, "window": window()}),
            &["window", "workspace"],
        ),
    ]
}

/// Workspaces, the layout and the overview.
pub(super) fn desktop_tools() -> Vec<ToolSpec> {
    vec![
        tool(
            "switch_workspace",
            "Show another workspace.",
            &json!({"workspace": {"type": "integer"}}),
            &["workspace"],
        ),
        tool(
            "set_layout",
            "Arrange tiled windows side by side (tall) or one at a time (monocle).",
            &json!({"layout": {"type": "string", "enum": ["tall", "monocle"]}}),
            &["layout"],
        ),
        tool(
            "show_overview",
            "Show or hide the overview of every window.",
            &json!({"visible": {"type": "boolean"}}),
            &["visible"],
        ),
    ]
}
