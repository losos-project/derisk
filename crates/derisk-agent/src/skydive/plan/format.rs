//! The shape a model's reply has to take.

use serde_json::{Value, json};

use super::Plan;

impl Plan<'_> {
    /// The reply as an OpenAI-style `response_format`, which a server turns
    /// into a grammar, so that even a small model answers with steps.
    pub(in crate::skydive) fn format(&self) -> Value {
        let mut steps = vec![
            Self::one(
                "step",
                "overlay_set",
                &json!({
                    "status": Self::text(),
                    "primitives": {
                        "type": "array",
                        "minItems": 1,
                        "maxItems": 6,
                        "items": {"anyOf": Self::shapes()},
                    },
                }),
            ),
            Self::one("step", "overlay_clear", &json!({})),
            Self::one("step", "done", &json!({"summary": Self::text()})),
        ];
        if self.acts() {
            steps.extend(Self::input());
        }
        json!({
            "type": "json_schema",
            "json_schema": {"name": "steps", "strict": true, "schema": {
                "type": "object",
                "properties": {"steps": {
                    "type": "array",
                    "minItems": 1,
                    "maxItems": 5,
                    "items": {"anyOf": steps},
                }},
                "required": ["steps"],
                "additionalProperties": false,
            }},
        })
    }

    fn input() -> [Value; 5] {
        let modifiers = json!({
            "type": "array",
            "maxItems": 3,
            "items": {"type": "string", "enum": ["ctrl", "alt", "shift", "super"]},
        });
        let actions = json!({
            "type": "string",
            "enum": ["click", "focus", "expand", "collapse", "increment", "decrement"],
        });
        let whole = json!({"type": "integer"});
        let (at, text) = (Self::place(), Self::text());
        [
            Self::one(
                "step",
                "act",
                &json!({"element": whole, "action": actions, "note": text}),
            ),
            Self::one("step", "click", &json!({"x": at, "y": at, "note": text})),
            Self::one("step", "type", &json!({"text": text})),
            Self::one(
                "step",
                "key",
                &json!({"name": text, "modifiers": modifiers}),
            ),
            Self::one("step", "scroll", &json!({"x": at, "y": at, "dy": whole})),
        ]
    }

    fn shapes() -> [Value; 3] {
        let (at, text) = (Self::place(), Self::text());
        [
            Self::one(
                "kind",
                "circle",
                &json!({"x": at, "y": at, "radius": at, "label": text}),
            ),
            Self::one(
                "kind",
                "rect_highlight",
                &json!({"x": at, "y": at, "width": at, "height": at, "label": text}),
            ),
            Self::one(
                "kind",
                "text_card",
                &json!({"x": at, "y": at, "text": text}),
            ),
        ]
    }

    fn place() -> Value {
        json!({"type": "integer", "minimum": 0, "maximum": 1000})
    }

    fn text() -> Value {
        json!({"type": "string"})
    }

    /// An object whose `tag` is `name`, with all of `fields`.
    fn one(tag: &str, name: &str, fields: &Value) -> Value {
        let mut properties = json!({tag: {"type": "string", "enum": [name]}});
        for (key, kind) in fields.as_object().into_iter().flatten() {
            properties[key] = kind.clone();
        }
        let required: Vec<&String> = properties
            .as_object()
            .into_iter()
            .flatten()
            .map(|f| f.0)
            .collect();
        json!({
            "type": "object",
            "required": required,
            "properties": properties,
            "additionalProperties": false,
        })
    }
}
