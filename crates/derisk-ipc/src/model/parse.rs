//! Reading a tool call as a small model writes it.

use serde_json::{Map, Value, json};

use super::tool::Tool;

/// Turns a value a small model sent as `"4"` into `4`, and drops `null`,
/// which some send for an argument they mean to leave out.
fn tidy(args: &Value) -> Map<String, Value> {
    let mut map = args.as_object().cloned().unwrap_or_default();
    map.retain(|_, v| !v.is_null());
    for key in ["window", "workspace", "element"] {
        if let Some(n) = map
            .get(key)
            .and_then(Value::as_str)
            .and_then(|s| s.trim().parse::<u64>().ok())
        {
            map.insert(key.to_owned(), json!(n));
        }
    }
    map
}

impl Tool {
    /// Parses a call to the tool `name` with `args`, as [`tools`](super::tools())
    /// lists them.
    ///
    /// # Errors
    /// When there is no such tool or an argument is wrong, said for the model to read.
    pub fn parse(name: &str, args: &Value) -> Result<Self, String> {
        let args = tidy(args);
        let text = |key: &str| -> Result<String, String> {
            args.get(key)
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .ok_or_else(|| format!("{name} needs \"{key}\""))
        };
        let number = |key: &str| -> Result<u64, String> {
            args.get(key)
                .and_then(Value::as_u64)
                .ok_or_else(|| format!("{name} needs \"{key}\" as a number"))
        };
        let optional = |key: &str| args.get(key).and_then(Value::as_str).map(str::to_owned);
        // The shell's own vocabulary checks the rest: an action is the
        // arguments with its name added.
        let act = |action: &str| -> Result<Self, String> {
            // A window tool takes an ID, never "the focused window": a
            // small model that leaves it out has usually lost track of
            // which window it meant, and the palette has focus anyway.
            if name.ends_with("_window") && name != "focus_window" {
                number("window")?;
            }
            let mut object = args.clone();
            object.insert("action".to_owned(), json!(action));
            if action == "session" {
                // The person asked for it in the palette; destructive ones
                // are still confirmed on screen, since the model is an agent.
                object.insert("confirmed".to_owned(), json!(true));
            }
            serde_json::from_value(Value::Object(object))
                .map(Self::Act)
                .map_err(|e| format!("{name}: {e}"))
        };
        Ok(match name {
            "get_desktop" => Self::GetDesktop,
            "list_apps" => Self::ListApps,
            "open_app" => Self::OpenApp { app: text("app")? },
            "close_window" => act("close")?,
            "focus_window" => act("focus")?,
            "snap_window" => act("snap")?,
            "minimize_window" => act("minimize")?,
            "move_window_to_workspace" => act("move_to_workspace")?,
            "switch_workspace" => act("switch_workspace")?,
            "set_layout" => act("set_layout")?,
            "show_overview" => act("overview")?,
            "open_url" => act("open_url")?,
            "search_web" => act("search_web")?,
            "open_file" => act("open")?,
            "session" => act("session")?,
            "get_settings" => Self::GetSettings,
            "change_setting" => Self::ChangeSetting {
                key: text("key")?,
                value: args
                    .get("value")
                    .map(|v| match v {
                        Value::String(s) => s.trim().to_owned(),
                        Value::Bool(b) => b.to_string(),
                        other => other.to_string(),
                    })
                    .ok_or_else(|| format!("{name} needs \"value\""))?,
            },
            "find_elements" => Self::FindElements {
                role: optional("role"),
                name: optional("name"),
                window: args.get("window").and_then(Value::as_u64),
            },
            "click_element" => Self::Click {
                element: number("element")?,
            },
            "type_text" => Self::TypeText {
                text: args
                    .get("text")
                    .and_then(Value::as_str)
                    .filter(|t| !t.is_empty())
                    .ok_or_else(|| format!("{name} needs \"text\""))?
                    .to_owned(),
            },
            "press_keys" => Self::PressKeys {
                keys: text("keys")?,
            },
            other => return Err(format!("there is no tool called {other}")),
        })
    }
}
