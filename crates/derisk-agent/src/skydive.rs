//! Fully-local Skydive computer-use loop for `derisk-agent`: resolves a
//! LosOS Box or on-device VLM endpoint, captures redacted overlay-free frames
//! and AccessKit trees over `derisk`'s live socket, and executes structured
//! annotation/action steps with strict Guide-mode and Stop enforcement.

pub mod desktop;
pub mod endpoint;
pub mod events;
mod input;
pub mod ipc;
pub mod local;
pub mod microphone;
mod models;
pub mod parse;
mod plan;
pub mod protocol;
pub mod runner;
pub mod screen;
pub mod service;
pub mod vad;
pub mod vlm;
pub mod voice;

use derisk_skydive::SkydiveMode;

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
pub use vad::{FRAME_SAMPLES, SAMPLE_RATE, VadConfig, VadSegmenter, encode_wav_pcm16};
pub use vlm::{Observation, OpenAiCompatVlm, VlmClient};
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
            max_tree_nodes: 80,
            guide_converts_input: true,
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
