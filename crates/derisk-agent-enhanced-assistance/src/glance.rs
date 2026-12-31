//! What a step is about, on the screen as it is.

use serde_json::Value;

use crate::protocol::EnhancedAssistanceStep;

/// The elements on the screen, as derisk's `tree` lists them.
#[derive(Clone, Copy)]
pub(super) struct Glance<'a>(pub(super) &'a Value);

impl<'a> Glance<'a> {
    pub(super) fn elements(self) -> impl Iterator<Item = &'a Value> {
        self.0["elements"].as_array().into_iter().flatten()
    }

    /// What `step` is for: what it presses, or what has the keyboard.
    pub(super) fn target(self, step: &EnhancedAssistanceStep) -> Option<&'a Value> {
        match step {
            EnhancedAssistanceStep::Act { element, .. } => {
                self.elements().find(|e| e["id"] == *element)
            }
            EnhancedAssistanceStep::Click { x, y, .. }
            | EnhancedAssistanceStep::Scroll { x, y, .. } => self.at(i64::from(*x), i64::from(*y)),
            EnhancedAssistanceStep::Type { .. } | EnhancedAssistanceStep::Key { .. } => {
                self.elements().find(|e| e["focused"] == true)
            }
            _ => None,
        }
    }

    /// The smallest element around a point.
    fn at(self, x: i64, y: i64) -> Option<&'a Value> {
        let side = |e: &Value, key: &str| e["bounds"][key].as_i64().unwrap_or_default();
        self.elements()
            .filter(|e| {
                (side(e, "x")..side(e, "x") + side(e, "w")).contains(&x)
                    && (side(e, "y")..side(e, "y") + side(e, "h")).contains(&y)
            })
            .min_by_key(|e| side(e, "w") * side(e, "h"))
    }

    /// Whether `step` is still for the same thing as it was `before`.
    pub(super) fn agrees(self, before: Glance<'_>, step: &EnhancedAssistanceStep) -> bool {
        let placed = matches!(step, EnhancedAssistanceStep::Click { .. });
        let what = |glance: Glance<'_>| {
            glance.target(step).map(|e| {
                let place = placed.then(|| e["bounds"].clone());
                (e["role"].clone(), Self::name(e), place)
            })
        };
        what(self) == what(before)
    }

    /// Its name without the digits, which clocks and counters change.
    fn name(element: &Value) -> String {
        let name = element["name"].as_str().unwrap_or_default();
        name.chars().filter(|c| !c.is_ascii_digit()).collect()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::Glance;
    use crate::EnhancedAssistanceStep;

    fn screen(name: &str, x: i32) -> Value {
        let bounds = json!({"x": x, "y": 0, "w": 50, "h": 20});
        json!({"elements": [
            {"id": 1, "role": "window", "name": "Mail", "bounds": {"x": 0, "y": 0, "w": 900, "h": 900}},
            {"id": 7, "role": "button", "name": name, "bounds": bounds},
        ]})
    }

    fn step(step: Value) -> EnhancedAssistanceStep {
        serde_json::from_value(step).expect("a step")
    }

    #[test]
    fn a_step_goes_stale_when_what_it_is_for_changes() {
        let click = step(json!({"step": "click", "x": 10, "y": 10}));
        let act = step(json!({"step": "act", "element": 7, "action": "click"}));
        let before = screen("Inbox 3", 0);
        let agrees = |now: Value, step| Glance(&now).agrees(Glance(&before), step);
        for step in [&click, &act] {
            assert!(agrees(screen("Inbox 4", 0), step), "only a counter");
            assert!(!agrees(screen("Delete", 0), step), "another button");
        }
        assert!(!agrees(screen("Inbox 3", 400), &click), "it moved away");
        assert!(agrees(screen("Inbox 3", 400), &act), "it is still that one");
    }
}
