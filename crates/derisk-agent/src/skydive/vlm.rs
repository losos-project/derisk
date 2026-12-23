//! Multimodal OpenAI-compatible vision client for local LosOS Box and
//! on-device inference servers.

use std::time::Duration;

use derisk_skydive::SkydiveMode;
use serde_json::{Value, json};

use crate::skydive::{
    endpoint::LocalEndpoint, local::LocalHttp, models::Models, parse::parse_steps, plan::Plan,
    protocol::SkydiveStep, screen::Screen,
};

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
    /// Gets the model ready, calling `say` with how that goes.
    fn prepare(&self, _say: &dyn Fn(&str)) -> Result<(), String> {
        Ok(())
    }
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
    /// The longest reply asked for. A model that rambles would not end.
    const MAX_TOKENS: u32 = 800;

    /// Builds a client for `endpoint` that waits five minutes for a reply: a
    /// computer without a graphics card needs one or two to read a screen.
    #[must_use]
    pub fn new(endpoint: LocalEndpoint) -> Self {
        Self {
            endpoint,
            timeout: Duration::from_mins(5),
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
        let plan = Plan(obs);
        let picture = format!("data:image/png;base64,{}", obs.screenshot_png_base64);
        json!({
            "model": self.endpoint.model,
            "temperature": 0.1,
            "max_tokens": Self::MAX_TOKENS,
            "response_format": plan.format(),
            "messages": [
                {"role": "system", "content": plan.system()},
                {"role": "user", "content": [
                    {"type": "image_url", "image_url": {"url": picture}},
                    {"type": "text", "text": plan.user()},
                ]},
            ],
        })
    }

    fn ask(&self, body: &Value) -> Result<String, String> {
        let base = &self.endpoint.base_url;
        let mut request = LocalHttp::client(self.timeout).post(&format!("{base}/chat/completions"));
        if let Some(key) = &self.endpoint.api_key {
            request = request.header("Authorization", &format!("Bearer {key}"));
        }
        let mut response = request
            .send_json(body)
            .map_err(|e| format!("The model at {base} did not answer: {e}"))?;
        let reply: Value = response
            .body_mut()
            .read_json()
            .map_err(|e| format!("The model at {base} answered something odd: {e}"))?;
        reply
            .pointer("/choices/0/message/content")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| {
                let why = reply.pointer("/error/message").and_then(Value::as_str);
                format!("The model at {base} failed: {}", why.unwrap_or("no reply"))
            })
    }
}

impl VlmClient for OpenAiCompatVlm {
    fn prepare(&self, say: &dyn Fn(&str)) -> Result<(), String> {
        Models(&self.endpoint).fetch(say)
    }

    fn next_steps(&self, observation: &Observation) -> Result<Vec<SkydiveStep>, String> {
        let screen = Screen {
            width: observation.width,
            height: observation.height,
        };
        let body = self.build_payload(observation);
        // A server that ignores `response_format` may need a second try.
        parse_steps(&self.ask(&body)?, screen).or_else(|_| parse_steps(&self.ask(&body)?, screen))
    }
}
