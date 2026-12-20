//! Multimodal OpenAI-compatible vision client for local LosOS Box and
//! on-device inference servers.

use std::time::Duration;

use derisk_skydive::SkydiveMode;
use serde_json::{Value, json};

use crate::skydive::{endpoint::LocalEndpoint, parse::parse_steps, protocol::SkydiveStep};

/// One desktop observation handed to the local vision-language model.
#[derive(Clone, Debug)]
pub struct Observation {
    /// Redacted, overlay-free PNG screenshot encoded as base64.
    pub screenshot_png_base64: String,
    /// Logical frame width in pixels.
    pub width: u32,
    /// Logical frame height in pixels.
    pub height: u32,
    /// Compact AccessKit accessibility tree summary.
    pub tree_summary: String,
    /// Active Skydive operating mode.
    pub mode: SkydiveMode,
    /// Active user goal or prompt.
    pub goal: String,
    /// Short log of previous steps taken in this session.
    pub history: Vec<String>,
}

/// Interface for a vision-language planner that returns structured next steps.
pub trait VlmClient {
    /// Requests the next structured steps for `observation`.
    fn next_steps(&self, observation: &Observation) -> Result<Vec<SkydiveStep>, String>;
}

/// OpenAI-compatible HTTP client targeting a local LosOS Box or on-device VLM.
#[derive(Clone, Debug)]
pub struct OpenAiCompatVlm {
    endpoint: LocalEndpoint,
    timeout: Duration,
}

impl OpenAiCompatVlm {
    /// Builds a client for `endpoint` with a 60-second inference timeout.
    #[must_use]
    pub fn new(endpoint: LocalEndpoint) -> Self {
        Self {
            endpoint,
            timeout: Duration::from_secs(60),
        }
    }

    /// Returns the resolved local endpoint metadata.
    #[must_use]
    pub fn endpoint(&self) -> &LocalEndpoint {
        &self.endpoint
    }

    /// Builds the OpenAI-compatible multimodal `/chat/completions` JSON body.
    #[must_use]
    pub fn build_payload(&self, obs: &Observation) -> Value {
        let mode_rule = match obs.mode {
            SkydiveMode::Act => {
                "Mode: ACT. Return overlay_set, overlay_clear, click, type, scroll, key, act, or done."
            }
            SkydiveMode::Guide => {
                "Mode: GUIDE. Never inject input. Only return overlay_set, overlay_clear, or done."
            }
        };
        let system = format!(
            "Control a LosOS desktop via JSON steps using {{\"step\":\"click\"|\"type\"|\"scroll\"|\"key\"|\"act\"|\"overlay_set\"|\"overlay_clear\"|\"done\",...}}. {mode_rule}"
        );
        let history = if obs.history.is_empty() {
            "(none)".to_owned()
        } else {
            obs.history.join("\n")
        };
        let user_text = format!(
            "Goal: {}\nScreen: {}x{}\nPrevious steps:\n{}\nAccessKit tree:\n{}",
            obs.goal, obs.width, obs.height, history, obs.tree_summary
        );
        json!({
            "model": self.endpoint.model,
            "temperature": 0.1,
            "messages": [
                {"role": "system", "content": system},
                {
                    "role": "user",
                    "content": [
                        {
                            "type": "image_url",
                            "image_url": {
                                "url": format!("data:image/png;base64,{}", obs.screenshot_png_base64)
                            }
                        },
                        {"type": "text", "text": user_text}
                    ]
                }
            ]
        })
    }
}

impl VlmClient for OpenAiCompatVlm {
    fn next_steps(&self, observation: &Observation) -> Result<Vec<SkydiveStep>, String> {
        let url = format!("{}/chat/completions", self.endpoint.base_url);
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(self.timeout))
            .build()
            .new_agent();
        let mut req = agent.post(&url);
        if let Some(key) = &self.endpoint.api_key {
            req = req.header("Authorization", &format!("Bearer {key}"));
        }
        let body = self.build_payload(observation);
        let mut response = req
            .send_json(&body)
            .map_err(|e| format!("local VLM request to {url} failed: {e}"))?;
        let parsed: Value = response
            .body_mut()
            .read_json()
            .map_err(|e| format!("local VLM returned invalid JSON: {e}"))?;
        let content = parsed
            .pointer("/choices/0/message/content")
            .and_then(Value::as_str)
            .ok_or_else(|| "local VLM response missing choices[0].message.content".to_owned())?;
        parse_steps(content)
    }
}
