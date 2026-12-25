//! Computer use: what the live session tells agents about the screen and
//! how it turns their requests into compositor input.
//!
//! The agent protocol types are in [`derisk_ipc::ipc`]; this module converts
//! between them and [`mcsapi_compositor`]'s accessibility tree, injected
//! input and frame captures.

use derisk_ipc::ipc::ElementAction;
use mcsapi::WindowId;
use mcsapi_compositor::accesskit::{Action, NodeId};
use serde_json::{Value, json};

mod input;
mod redaction;
mod registered;
mod role;
mod screenshot;
mod tree;
pub use input::{inputs, parse_chord};
pub use redaction::{redaction_hints, scale_hints, secret_app};
pub use registered::subtree;
pub use screenshot::{base64, png, save_picture, save_screenshot, screenshot_dir};
pub use tree::{find_json, tree_json};

/// The accessibility action `action` stands for.
#[must_use]
pub fn element_action(action: ElementAction) -> Action {
    match action {
        ElementAction::Click => Action::Click,
        ElementAction::Focus => Action::Focus,
        ElementAction::SetValue => Action::SetValue,
        ElementAction::Increment => Action::Increment,
        ElementAction::Decrement => Action::Decrement,
        ElementAction::Expand => Action::Expand,
        ElementAction::Collapse => Action::Collapse,
        ElementAction::ScrollIntoView => Action::ScrollIntoView,
        ElementAction::ScrollUp => Action::ScrollUp,
        ElementAction::ScrollDown => Action::ScrollDown,
    }
}

fn action_name(action: Action) -> Option<&'static str> {
    Some(match action {
        Action::Click => "click",
        Action::Focus => "focus",
        Action::SetValue => "set_value",
        Action::Increment => "increment",
        Action::Decrement => "decrement",
        Action::Expand => "expand",
        Action::Collapse => "collapse",
        Action::ScrollIntoView => "scroll_into_view",
        Action::ScrollUp => "scroll_up",
        Action::ScrollDown => "scroll_down",
        _ => return None,
    })
}

/// The protocol name of an action on a registered node, for the event
/// sent to the program that registered it.
#[must_use]
pub fn action_event(window: WindowId, node: NodeId, action: Action, value: Option<&str>) -> Value {
    json!({
        "event": "action",
        "window": window.get(),
        "node": node.0,
        "action": action_name(action),
        "value": value,
    })
}
