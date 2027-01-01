//! The tools the model is offered.

use serde_json::{Value, json};
use tinycode::provider::ToolSpec;

use derisk_actions::action::Action;

mod windows;

/// The tools, as the provider sends them.
#[must_use]
pub fn tools() -> Vec<ToolSpec> {
    [
        windows::app_tools(),
        windows::window_tools(),
        windows::desktop_tools(),
        web_and_file_tools(),
        settings_tools(),
        screen_tools(),
        session_tools(),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// One tool, whose arguments are `properties`, of which it needs `required`.
fn tool(
    name: &'static str,
    description: &'static str,
    properties: &Value,
    required: &[&str],
) -> ToolSpec {
    ToolSpec {
        name,
        description,
        parameters: json!({"type": "object", "properties": properties, "required": required}),
    }
}

/// Web pages and files.
fn web_and_file_tools() -> Vec<ToolSpec> {
    vec![
        tool(
            "open_url",
            "Open a web page in the browser.",
            &json!({"url": {"type": "string", "description": "An https:// or http:// address"}}),
            &["url"],
        ),
        tool(
            "search_web",
            "Search the web in the browser.",
            &json!({"query": {"type": "string"}}),
            &["query"],
        ),
        tool(
            "open_file",
            "Open a file or folder in its app. The person is asked first.",
            &json!({"path": {"type": "string", "description": "Absolute path"}}),
            &["path"],
        ),
    ]
}

/// The desktop's settings.
fn settings_tools() -> Vec<ToolSpec> {
    vec![
        tool(
            "get_settings",
            "Read the desktop's settings, one key = value per line.",
            &json!({}),
            &[],
        ),
        tool(
            "change_setting",
            "Change one desktop setting, such as appearance.scheme to light. The person is asked first.",
            &json!({"key": {"type": "string", "description": "A key from get_settings"}, "value": {"type": "string"}}),
            &["key", "value"],
        ),
    ]
}

/// Using what is on the screen, as a person would.
fn screen_tools() -> Vec<ToolSpec> {
    vec![
        tool(
            "find_elements",
            "Find buttons, fields, tabs and other elements on screen by role and name.",
            &json!({"role": {"type": "string", "description": "button, text_input, switch, check_box, menu_item, list_item, tab, link, ..."}, "name": {"type": "string", "description": "Part of the element's name"}, "window": {"type": "integer"}}),
            &[],
        ),
        tool(
            "click_element",
            "Click an element from find_elements. The person is asked first.",
            &json!({"element": {"type": "integer"}}),
            &["element"],
        ),
        tool(
            "type_text",
            "Type text into the focused field. The person is asked first.",
            &json!({"text": {"type": "string"}}),
            &["text"],
        ),
        tool(
            "press_keys",
            "Press a key chord such as ctrl+s, enter or escape. The person is asked first.",
            &json!({"keys": {"type": "string"}}),
            &["keys"],
        ),
    ]
}

/// Ending or pausing the session.
fn session_tools() -> Vec<ToolSpec> {
    vec![tool(
        "session",
        "Lock the screen, suspend, log out, restart or power off. The person is asked first.",
        &json!({"op": {"type": "string", "enum": ["lock", "suspend", "logout", "reboot", "power_off"]}}),
        &["op"],
    )]
}

/// What a tool that ran `action` tells the model. Saying which step was
/// done, not just that one was, keeps a small model from losing track of
/// the steps left and calling the request done after the first.
#[must_use]
pub fn did(action: &Action) -> String {
    format!("Done: {}.", action.label())
}
