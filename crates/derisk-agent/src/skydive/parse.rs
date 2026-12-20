//! Step response parsing and AccessKit tree compaction.

use serde_json::Value;

use crate::skydive::protocol::SkydiveStep;

/// Parses one or more [`SkydiveStep`] values from a local model's text reply.
pub fn parse_steps(raw: &str) -> Result<Vec<SkydiveStep>, String> {
    let json_text = strip_code_fence(raw).trim();
    if let Ok(steps) = serde_json::from_str::<Vec<SkydiveStep>>(json_text) {
        return Ok(steps);
    }
    if let Ok(step) = serde_json::from_str::<SkydiveStep>(json_text) {
        return Ok(vec![step]);
    }
    if let Ok(val) = serde_json::from_str::<Value>(json_text)
        && let Some(arr) = val.get("steps")
        && let Ok(steps) = serde_json::from_value::<Vec<SkydiveStep>>(arr.clone())
    {
        return Ok(steps);
    }
    Err(format!("invalid Skydive step payload: {json_text}"))
}

fn strip_code_fence(raw: &str) -> &str {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed.strip_prefix("```") {
        let after_lang = rest.find('\n').map_or(rest, |i| &rest[i + 1..]);
        after_lang.strip_suffix("```").unwrap_or(after_lang)
    } else {
        trimmed
    }
}

/// Produces a compact text summary of `derisk`'s AccessKit `tree` response.
#[must_use]
pub fn compact_tree_summary(tree: &Value, max_nodes: usize) -> String {
    let mut lines = Vec::new();
    collect_nodes(tree, &mut lines, max_nodes);
    if lines.is_empty() {
        "(empty accessibility tree)".into()
    } else {
        lines.join("\n")
    }
}

fn collect_nodes(node: &Value, out: &mut Vec<String>, limit: usize) {
    if out.len() >= limit {
        return;
    }
    if let Some(obj) = node.as_object() {
        if let (Some(id), Some(role)) = (
            obj.get("id").and_then(Value::as_u64),
            obj.get("role").and_then(Value::as_str),
        ) {
            let name = obj.get("name").and_then(Value::as_str).unwrap_or("");
            let bounds = obj
                .get("bounds")
                .map(ToString::to_string)
                .unwrap_or_default();
            out.push(
                format!("#{id} [{role}] \"{name}\" {bounds}")
                    .trim_end()
                    .to_owned(),
            );
        }
        for key in ["nodes", "children", "windows", "elements"] {
            if let Some(arr) = obj.get(key).and_then(Value::as_array) {
                for child in arr {
                    collect_nodes(child, out, limit);
                }
            }
        }
    } else if let Some(arr) = node.as_array() {
        for child in arr {
            collect_nodes(child, out, limit);
        }
    }
}
