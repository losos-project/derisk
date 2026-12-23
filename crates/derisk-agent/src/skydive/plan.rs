//! What a model is told, and the shape its reply has to take.

use derisk_skydive::SkydiveMode;
use serde_json::{Value, json};

use crate::skydive::vlm::Observation;

/// The question put to a model for one look at the screen.
pub(super) struct Plan<'a>(pub(super) &'a Observation);

impl Plan<'_> {
    const TASK: &'static str = "\
You control a Linux desktop for a person. You get their goal, a screenshot and \
a list of what is on the screen, and answer with the next steps as JSON: \
{\"steps\": [...]}. Give only steps you are sure of from this screenshot. You \
get a new one after them. Places are \"x\" and \"y\" from 0 to 1000 across the \
width and the height of the screen. The steps are:\n";

    const ACT: &'static str = "\
{\"step\":\"act\",\"element\":7,\"action\":\"click\",\"note\":\"Open Files\"} presses \
element #7 of the list. Prefer it for whatever the list has.\n\
{\"step\":\"click\",\"x\":500,\"y\":20,\"note\":\"Search\"} clicks the middle of \
something the list does not have.\n\
{\"step\":\"type\",\"text\":\"hello\"} types where the keyboard focus is.\n\
{\"step\":\"key\",\"name\":\"s\",\"modifiers\":[\"ctrl\"]} presses a key or a \
shortcut: a letter, enter, tab, escape, backspace, delete, up, down, f5.\n\
{\"step\":\"scroll\",\"x\":500,\"y\":500,\"dy\":400} scrolls down there, or up when \
dy is negative.\n";

    const SHOW: &'static str = "\
{\"step\":\"overlay_set\",\"status\":\"Press Save\",\"primitives\":[...]} draws on \
the screen for the person: {\"kind\":\"circle\",\"x\":,\"y\":,\"radius\":20,\
\"label\":} around a point, {\"kind\":\"rect_highlight\",\"x\":,\"y\":,\"width\":,\
\"height\":,\"label\":} around an area from its top left corner, \
{\"kind\":\"text_card\",\"x\":,\"y\":,\"text\":} for a note.\n\
{\"step\":\"overlay_clear\"} removes the drawings.\n\
{\"step\":\"done\",\"summary\":\"...\"} ends the task and tells the person how it \
went. Put it last after the steps that reach the goal, or alone once the \
screenshot shows that the goal is reached or cannot be.\n";

    const GUIDE: &'static str = "\
The person does everything themselves. You cannot click or type. Draw what to \
press next and say so in \"status\".";

    const FILM: &'static str = "\
\nThe last picture is the screen now. The smaller ones before it show how it \
got there over the last seconds, oldest first.\n";

    fn acts(&self) -> bool {
        self.0.mode == SkydiveMode::Act
    }

    /// The task and the steps there are.
    pub(super) fn system(&self) -> String {
        let mut told = if self.acts() {
            [Self::TASK, Self::ACT, Self::SHOW].concat()
        } else {
            [Self::TASK, Self::SHOW, Self::GUIDE].concat()
        };
        if !self.0.film.is_empty() {
            told += Self::FILM;
        }
        if !self.0.instructions.trim().is_empty() {
            told += "\nThe person always wants this kept to:\n";
            told += self.0.instructions.trim();
        }
        told
    }

    /// The goal and how far it is.
    pub(super) fn user(&self) -> String {
        let seen = self.0;
        let history = if seen.history.is_empty() {
            "(none)".to_owned()
        } else {
            seen.history.join("\n")
        };
        format!(
            "On the screen, with the middle of each:\n{}\n\nGoal: {}\nSteps so far:\n{history}",
            seen.tree_summary, seen.goal
        )
    }

    /// The reply as an OpenAI-style `response_format`, which a server turns
    /// into a grammar, so that even a small model answers with steps.
    pub(super) fn format(&self) -> Value {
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
