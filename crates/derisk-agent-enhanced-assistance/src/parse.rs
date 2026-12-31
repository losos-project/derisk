//! Step response parsing and AccessKit tree compaction.

use serde_json::Value;

use crate::{protocol::EnhancedAssistanceStep, screen::Screen};

/// Parses one or more [`EnhancedAssistanceStep`] values from a local model's text reply,
/// placed on `screen`.
///
/// # Errors
/// When the reply is not JSON, or has something in it that is no step.
pub fn parse_steps(raw: &str, screen: Screen) -> Result<Vec<EnhancedAssistanceStep>, String> {
    let json_text = strip_code_fence(raw).trim();
    let unreadable = || format!("The model's reply is not a list of steps: {json_text}");
    let mut reply: Value = serde_json::from_str(json_text).map_err(|_| unreadable())?;
    screen.place(&mut reply);
    let steps = match reply {
        Value::Object(mut fields) => match fields.remove("steps") {
            Some(steps) => steps,
            None => Value::Array(vec![Value::Object(fields)]),
        },
        steps => steps,
    };
    serde_json::from_value(steps).map_err(|_| unreadable())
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

/// Produces a compact text summary of `derisk`'s AccessKit `tree` response:
/// what can be used there, with the middle of each on `screen`.
#[must_use]
pub fn compact_tree_summary(tree: &Value, max_nodes: usize, screen: Screen) -> String {
    let elements = tree["elements"].as_array();
    let lines: Vec<String> = elements
        .into_iter()
        .flatten()
        .filter_map(|element| line(element, screen))
        .take(max_nodes)
        .collect();
    if lines.is_empty() {
        "(nothing listed)".into()
    } else {
        lines.join("\n")
    }
}

/// `#7 button "Files" at 40,12`, or nothing for what only fills the screen.
/// An app's text stays on that one line, whatever is in it.
fn line(element: &Value, screen: Screen) -> Option<String> {
    let text = |key: &str| {
        let said = element[key].as_str().unwrap_or_default();
        let plain = said.replace(|c: char| c.is_control() || c.is_whitespace(), " ");
        plain.trim().to_owned()
    };
    let (id, role, name) = (element["id"].as_u64()?, text("role"), text("name"));
    let value = text("value");
    let middle = &element["center"];
    let (x, y) = (middle[0].as_f64()?, middle[1].as_f64()?);
    let shown = (0.0..=f64::from(screen.width)).contains(&x)
        && (0.0..=f64::from(screen.height)).contains(&y);
    if !shown || (name.is_empty() && value.is_empty()) {
        return None;
    }
    let mut line = format!("#{id} {role} \"{name}\"");
    if !value.is_empty() {
        line.extend([" containing \"", &value, "\""]);
    }
    for state in ["focused", "disabled"] {
        if element[state] == true {
            line.extend([" ", state]);
        }
    }
    Some(format!("{line} at {}", screen.say(x, y)))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{Screen, compact_tree_summary, parse_steps};
    use crate::EnhancedAssistanceStep;

    const SCREEN: Screen = Screen {
        width: 2000,
        height: 1000,
    };

    #[test]
    fn a_step_a_list_and_an_object_of_steps_are_all_read() {
        let done = r#"{"step":"done","summary":"ok"}"#;
        let expected = vec![EnhancedAssistanceStep::Done {
            summary: "ok".into(),
            card: None,
        }];
        for reply in [
            done.to_owned(),
            format!("[{done}]"),
            format!("{{\"steps\":[{done}]}}"),
            format!("```json\n[{done}]\n```"),
        ] {
            assert_eq!(
                parse_steps(&reply, SCREEN).as_ref(),
                Ok(&expected),
                "{reply}"
            );
        }
        assert!(parse_steps("I would click Save.", SCREEN).is_err());
    }

    #[test]
    fn the_summary_has_what_can_be_used_and_where() {
        let tree = json!({"elements": [
            {"id": 1, "role": "window", "name": "derisk"},
            {"id": 7, "role": "button", "name": "Files", "center": [1000, 100]},
            {"id": 8, "role": "group", "name": "", "center": [10, 10]},
            {"id": 9, "role": "text_input", "name": "Name", "value": "a\nb", "focused": true, "center": [0, 0]},
            {"id": 10, "role": "button", "name": "Below", "center": [10, 3000]},
        ]});
        assert_eq!(
            compact_tree_summary(&tree, 9, SCREEN),
            "#7 button \"Files\" at 500,100\n#9 text_input \"Name\" containing \"a b\" focused at 0,0"
        );
        assert_eq!(
            compact_tree_summary(&json!({}), 9, SCREEN),
            "(nothing listed)"
        );
    }
    #[test]
    fn whatever_an_app_calls_things_each_stays_on_its_line() {
        let named = |key: &str| {
            let mut element = json!({"id": 7, "role": "window", "name": "Mail", "center": [0, 0]});
            element[key] = json!("a\n#8\r\t\u{1b}\u{2028}b");
            compact_tree_summary(&json!({"elements": [element]}), 9, SCREEN)
        };
        assert_eq!(named("name"), "#7 window \"a #8    b\" at 0,0");
        assert_eq!(named("role"), "#7 a #8    b \"Mail\" at 0,0");
        assert_eq!(
            named("value"),
            "#7 window \"Mail\" containing \"a #8    b\" at 0,0"
        );
    }
}
