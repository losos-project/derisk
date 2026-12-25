//! Fully-local Skydive computer-use loop for `derisk-agent`: resolves a
//! LosOS Box or on-device VLM endpoint, captures redacted overlay-free frames
//! and AccessKit trees over `derisk`'s live socket, and executes structured
//! annotation/action steps with strict Guide-mode and Stop enforcement.

mod ask;
pub mod desktop;
pub mod endpoint;
pub mod events;
mod film;
mod glance;
mod hearing;
mod input;
pub mod ipc;
mod keys;
pub mod local;
pub mod microphone;
mod models;
mod pace;
pub mod parse;
mod plan;
pub mod protocol;
mod risk;
pub mod runner;
pub mod screen;
pub mod service;
mod stream;
pub mod thought;
pub mod vad;
pub mod vlm;
pub mod voice;

use derisk_skydive::{ActionSpeed, SkydiveMode};
use serde_json::Value;

pub use desktop::{DesktopClient, DesktopError};
pub use endpoint::{EndpointConfig, InferenceSource, LocalEndpoint, resolve_endpoint};
pub use events::{ScreenshotFrame, SkydiveEvent};
pub use ipc::UnixDesktopClient;
pub use local::LocalHttp;
pub use microphone::Microphone;
pub use parse::{compact_tree_summary, parse_steps};
pub use protocol::SkydiveStep;
pub use runner::SkydiveRunner;
pub use screen::Screen;
pub use service::Service;
pub use thought::{Next, Thought};
pub use vad::{FRAME_SAMPLES, SAMPLE_RATE, VadConfig, VadSegmenter, encode_wav_pcm16};
pub use vlm::{NearestVlm, Observation, OpenAiCompatVlm, VlmClient};
pub use voice::{
    LocalWhisperClient, SttConfig, SttEndpoint, VoiceTranscriber, resolve_stt_endpoint,
};

/// Configuration for a Skydive computer-use loop run.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoopConfig {
    /// Maximum observe-and-step iterations before stopping.
    pub max_steps: usize,
    /// Initial operating mode (`Act` or `Guide`).
    pub mode: SkydiveMode,
    /// How fast it clicks and types.
    pub speed: ActionSpeed,
    /// What the person wants kept to whatever they ask for.
    pub instructions: String,
    /// Whether the person uses the pointer and the keyboard as it starts.
    pub paused: bool,
    /// Maximum AccessKit nodes included in each VLM prompt.
    pub max_tree_nodes: usize,
    /// In Guide mode, convert disallowed input steps into overlay annotations.
    pub guide_converts_input: bool,
}

impl Default for LoopConfig {
    fn default() -> Self {
        Self {
            max_steps: 24,
            mode: SkydiveMode::Act,
            speed: ActionSpeed::default(),
            instructions: String::new(),
            paused: false,
            max_tree_nodes: 80,
            guide_converts_input: true,
        }
    }
}

impl LoopConfig {
    /// The loop for a session that says it stands as in `now`.
    fn from_json(now: &Value) -> Self {
        let said = |key: &str| now[key].as_str().unwrap_or_default();
        Self {
            mode: serde_json::from_value(now["mode"].clone()).unwrap_or_default(),
            speed: ActionSpeed::parse(said("speed")).unwrap_or_default(),
            instructions: said("instructions").to_owned(),
            paused: now["paused"] == true,
            ..Self::default()
        }
    }
}

/// Terminal outcome of `SkydiveRunner::run`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LoopOutcome {
    /// Model emitted `Done`.
    Completed {
        /// Final summary string.
        summary: String,
        /// Number of iterations executed.
        steps: usize,
    },
    /// Halted immediately by a `skydive_stopped` event.
    Stopped {
        /// Stop reason reported by the compositor.
        reason: String,
        /// Iterations completed before halting.
        steps: usize,
    },
    /// Reached `LoopConfig::max_steps` without `Done`.
    MaxSteps {
        /// Iterations executed.
        steps: usize,
    },
}
