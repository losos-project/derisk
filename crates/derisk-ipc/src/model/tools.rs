//! The tools the model is offered.

use serde_json::{Value, json};
use tinycode::provider::ToolSpec;

use derisk_actions::action::Action;

/// The tools, as the provider sends them.
#[must_use]
pub fn tools() -> Vec<ToolSpec> {
    let window = || json!({"type": "integer", "description": "Window ID from get_desktop"});
    let tool = |name: &'static str,
                description: &'static str,
                properties: Value,
                required: &[&str]| {
        ToolSpec {
            name,
            description,
            parameters: json!({"type": "object", "properties": properties, "required": required}),
        }
    };
    vec![
        tool(
            "get_desktop",
            "List the open windows (ID, app, title, focus) on each workspace.",
            json!({}),
            &[],
        ),
        tool(
            "list_apps",
            "List the installed apps with the ID to open each by.",
            json!({}),
            &[],
        ),
        tool(
            "open_app",
            "Open an app and wait for its window. Returns the new window's ID.",
            json!({"app": {"type": "string", "description": "App ID from list_apps, or its name"}}),
            &["app"],
        ),
        tool(
            "close_window",
            "Close a window.",
            json!({"window": window()}),
            &["window"],
        ),
        tool(
            "focus_window",
            "Bring a window to the front, switching workspace if needed.",
            json!({"window": {"type": "integer"}}),
            &["window"],
        ),
        tool(
            "snap_window",
            "Snap a window to part of the screen, or fill it.",
            json!({"zone": {"type": "string", "enum": ["left", "right", "top_left", "top_right", "bottom_left", "bottom_right", "maximize"]}, "window": window()}),
            &["window", "zone"],
        ),
        tool(
            "minimize_window",
            "Minimize a window.",
            json!({"window": window()}),
            &["window"],
        ),
        tool(
            "move_window_to_workspace",
            "Move a window to another workspace. One past the last opens a new one.",
            json!({"workspace": {"type": "integer"}, "window": window()}),
            &["window", "workspace"],
        ),
        tool(
            "switch_workspace",
            "Show another workspace.",
            json!({"workspace": {"type": "integer"}}),
            &["workspace"],
        ),
        tool(
            "set_layout",
            "Arrange tiled windows side by side (tall) or one at a time (monocle).",
            json!({"layout": {"type": "string", "enum": ["tall", "monocle"]}}),
            &["layout"],
        ),
        tool(
            "show_overview",
            "Show or hide the overview of every window.",
            json!({"visible": {"type": "boolean"}}),
            &["visible"],
        ),
        tool(
            "open_url",
            "Open a web page in the browser.",
            json!({"url": {"type": "string", "description": "An https:// or http:// address"}}),
            &["url"],
        ),
        tool(
            "search_web",
            "Search the web in the browser.",
            json!({"query": {"type": "string"}}),
            &["query"],
        ),
        tool(
            "open_file",
            "Open a file or folder in its app. The person is asked first.",
            json!({"path": {"type": "string", "description": "Absolute path"}}),
            &["path"],
        ),
        tool(
            "get_settings",
            "Read the desktop's settings, one key = value per line.",
            json!({}),
            &[],
        ),
        tool(
            "change_setting",
            "Change one desktop setting, such as appearance.scheme to light. The person is asked first.",
            json!({"key": {"type": "string", "description": "A key from get_settings"}, "value": {"type": "string"}}),
            &["key", "value"],
        ),
        tool(
            "find_elements",
            "Find buttons, fields, tabs and other elements on screen by role and name.",
            json!({"role": {"type": "string", "description": "button, text_input, check_box, menu_item, list_item, tab, link, ..."}, "name": {"type": "string", "description": "Part of the element's name"}, "window": {"type": "integer"}}),
            &[],
        ),
        tool(
            "click_element",
            "Click an element from find_elements. The person is asked first.",
            json!({"element": {"type": "integer"}}),
            &["element"],
        ),
        tool(
            "type_text",
            "Type text into the focused field. The person is asked first.",
            json!({"text": {"type": "string"}}),
            &["text"],
        ),
        tool(
            "press_keys",
            "Press a key chord such as ctrl+s, enter or escape. The person is asked first.",
            json!({"keys": {"type": "string"}}),
            &["keys"],
        ),
        tool(
            "session",
            "Lock the screen, suspend, log out, restart or power off. The person is asked first.",
            json!({"op": {"type": "string", "enum": ["lock", "suspend", "logout", "reboot", "power_off"]}}),
            &["op"],
        ),
    ]
}

/// What a tool that ran `action` tells the model. Saying which step was
/// done, not just that one was, keeps a small model from losing track of
/// the steps left and calling the request done after the first.
#[must_use]
pub fn did(action: &Action) -> String {
    format!("Done: {}.", action.label())
}
