//! Multimodal OpenAI-compatible vision client for local LosOS Box and
//! on-device inference servers.

use std::{sync::mpsc, time::Duration};

use derisk_enhanced_assistance::EnhancedAssistanceMode;
use serde_json::{Value, json};

use crate::{
    ask::Question,
    endpoint::{EndpointConfig, LocalEndpoint, http_probe, resolve_endpoint},
    local::LocalHttp,
    models::Models,
    plan::Plan,
    screen::Screen,
    thought::Thought,
};

/// One desktop observation handed to the local vision-language model.
#[derive(Clone, Debug)]
pub struct Observation {
    /// Redacted, overlay-free PNG screenshot encoded as base64.
    pub screenshot_png_base64: String,
    /// Smaller ones from the seconds before it, oldest first.
    pub film: Vec<String>,
    /// Logical frame width in pixels.
    pub width: u32,
    /// Logical frame height in pixels.
    pub height: u32,
    /// Compact AccessKit accessibility tree summary.
    pub tree_summary: String,
    /// Active Enhanced Assistance operating mode.
    pub mode: EnhancedAssistanceMode,
    /// Active user goal or prompt.
    pub goal: String,
    /// What the person wants kept to whatever the goal.
    pub instructions: String,
    /// Short log of previous steps taken in this session.
    pub history: Vec<String>,
}

/// Interface for a vision-language planner that returns structured next steps.
pub trait VlmClient {
    /// Gets the model ready, calling `say` with how that goes.
    ///
    /// # Errors
    /// When there is no server for the model, or it cannot get it.
    fn prepare(&mut self, _say: &dyn Fn(&str)) -> Result<(), String> {
        Ok(())
    }
    /// Whether what it sees leaves this computer.
    fn is_remote(&self) -> bool;
    /// Starts on the next steps for what is `seen`.
    fn think(&self, seen: &Observation) -> Thought;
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
        let pictures = obs.film.iter().chain([&obs.screenshot_png_base64]);
        let mut said: Vec<Value> = pictures
            .map(|png| format!("data:image/png;base64,{png}"))
            .map(|url| json!({"type": "image_url", "image_url": {"url": url}}))
            .collect();
        said.push(json!({"type": "text", "text": plan.user()}));
        json!({
            "model": self.endpoint.model,
            "stream": true,
            "temperature": 0.1,
            "max_tokens": Self::MAX_TOKENS,
            "response_format": plan.format(),
            "messages": [
                {"role": "system", "content": plan.system()},
                {"role": "user", "content": said},
            ],
        })
    }
}

impl VlmClient for OpenAiCompatVlm {
    fn prepare(&mut self, say: &dyn Fn(&str)) -> Result<(), String> {
        Models(&self.endpoint).fetch(say)
    }

    fn is_remote(&self) -> bool {
        self.endpoint.is_remote()
    }

    fn think(&self, seen: &Observation) -> Thought {
        let question = Question {
            endpoint: self.endpoint.clone(),
            call: LocalHttp::client(self.timeout),
            body: self.build_payload(seen),
            screen: Screen {
                width: seen.width,
                height: seen.height,
            },
        };
        let (answers, steps) = mpsc::channel();
        let call = question.call.clone();
        std::thread::spawn(move || question.ask(&answers));
        Thought::new(steps, call)
    }
}

/// The model of whatever server is there when it is needed: the server may
/// come up, or move to the LosOS Box, while Enhanced Assistance runs.
#[derive(Clone, Debug, Default)]
pub struct NearestVlm(Option<OpenAiCompatVlm>);

impl VlmClient for NearestVlm {
    fn prepare(&mut self, say: &dyn Fn(&str)) -> Result<(), String> {
        let endpoint = resolve_endpoint(&EndpointConfig::from_env(), http_probe)?;
        self.0.insert(OpenAiCompatVlm::new(endpoint)).prepare(say)
    }

    fn is_remote(&self) -> bool {
        self.0.as_ref().is_none_or(VlmClient::is_remote)
    }

    fn think(&self, seen: &Observation) -> Thought {
        let nobody = || Err("There is no model yet".to_owned()).into();
        self.0.as_ref().map_or_else(nobody, |vlm| vlm.think(seen))
    }
}
