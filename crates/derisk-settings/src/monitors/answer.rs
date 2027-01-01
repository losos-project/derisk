//! What the session answers about the monitors.

use std::time::Duration;

use derisk_settings_model::Settings;
use serde_json::{Value, json};

use super::{Answer, Change, Monitor};
use crate::agent::Agent;

impl Answer {
    /// The session's next answer: once the monitors are laid out as `change`
    /// says, or without one once they are not as in this answer, for half a
    /// minute at most. Waits, so call it off the UI thread.
    /// # Errors
    /// What went wrong, when there is no session or it refused.
    pub fn next(&self, change: Option<&Change>) -> Result<Self, String> {
        let request = json!({
            "method": "monitors",
            "settings": change.map(|change| change.layout().to_text()),
            "moved": change.and_then(|change| change.moved()),
            "seen": change.is_none().then_some(&self.told),
        });
        // Monitors take some seconds to show another mode.
        let patience = if change.is_some() { 10 } else { 40 };
        let answer = Agent::call_within(Duration::from_secs(patience), &request)?;
        Self::read(&answer).ok_or_else(|| "the session's answer makes no sense".to_owned())
    }

    pub(super) fn read(answer: &Value) -> Option<Self> {
        let text = answer["settings"].as_str()?;
        let monitors = answer["monitors"].as_array()?.iter().map(Self::monitor);
        Some(Self {
            layout: Settings::parse(text).0.monitors,
            monitors: monitors.collect::<Option<_>>()?,
            told: answer.clone(),
        })
    }

    fn monitor(monitor: &Value) -> Option<Monitor> {
        let text = |key: &str| Some(monitor[key].as_str()?.to_owned());
        let modes = monitor["modes"].as_array()?.iter();
        let side = |side: &Value| side.as_i64().and_then(|n| i32::try_from(n).ok());
        let area = monitor["area"].as_array().and_then(|sides| {
            let sides: Option<Vec<i32>> = sides.iter().map(side).collect();
            sides?.try_into().ok()
        });
        Some(Monitor {
            name: text("name")?,
            label: text("label")?,
            modes: modes
                .filter_map(|mode| mode.as_str()?.parse().ok())
                .collect(),
            mode: monitor["mode"].as_str()?.parse().ok()?,
            area,
        })
    }
}
