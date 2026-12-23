//! `derisk-agent skydive`: the process derisk runs beside its overlay. It
//! lives from the overlay's opening until Stop, which kills it.

use std::path::{Path, PathBuf};

use derisk_skydive::SkydiveMode;

use crate::skydive::{
    EndpointConfig, LoopConfig, LoopOutcome, OpenAiCompatVlm, SkydiveRunner, UnixDesktopClient,
    desktop::{DesktopClient as _, DesktopError},
    endpoint::http_probe,
    events::SkydiveEvent,
    resolve_endpoint,
};

/// Skydive's agent for one opening of the overlay.
pub struct Service {
    desktop: UnixDesktopClient,
    mode: SkydiveMode,
}

impl Service {
    /// Serves the session whose agent protocol is on `socket`, or on the
    /// usual one, until Skydive stops.
    pub fn run(socket: Option<PathBuf>) -> Result<(), String> {
        let socket = socket.map_or_else(UnixDesktopClient::default_socket, Ok)?;
        Self::attach(&socket)?.serve()?;
        Ok(())
    }

    fn attach(socket: &Path) -> Result<Self, DesktopError> {
        let desktop = UnixDesktopClient::connect(socket)?;
        Ok(Self {
            desktop,
            mode: SkydiveMode::default(),
        })
    }

    fn serve(mut self) -> Result<(), DesktopError> {
        let now = self.desktop.subscribe()?;
        self.mode = serde_json::from_value(now["mode"].clone()).unwrap_or_default();
        let mut next = SkydiveEvent::from_json(&now["asked"]).or_else(|| self.desktop.next_event());
        while let Some(event) = next {
            match event {
                SkydiveEvent::Stopped { .. } => break,
                SkydiveEvent::UserPrompt { text, .. } => {
                    let Some(said) = self.pursue(&text) else {
                        break;
                    };
                    self.desktop.status(&said, None)?;
                }
                SkydiveEvent::ModeChanged { mode } | SkydiveEvent::Started { mode } => {
                    self.mode = mode;
                }
                SkydiveEvent::MicrophoneFailed { message } => {
                    self.desktop.status(&message, Some(false))?;
                }
                SkydiveEvent::Microphone { .. } => {}
            }
            next = self.desktop.next_event();
        }
        Ok(())
    }

    /// Works on `goal` and says how that ended, unless Skydive was stopped.
    fn pursue(&mut self, goal: &str) -> Option<String> {
        // Looked up each time: the server may have come up since.
        let endpoint = match resolve_endpoint(&EndpointConfig::from_env(), http_probe) {
            Ok(endpoint) => endpoint,
            Err(error) => return Some(error),
        };
        let config = LoopConfig {
            mode: self.mode,
            ..LoopConfig::default()
        };
        let mut runner = SkydiveRunner::new(&self.desktop, OpenAiCompatVlm::new(endpoint), config);
        let outcome = runner.run(goal);
        self.mode = runner.mode();
        match outcome {
            Ok(LoopOutcome::Completed { summary, .. }) => Some(summary),
            Ok(LoopOutcome::MaxSteps { steps }) => {
                Some(format!("Gave up after {steps} looks at the screen"))
            }
            Ok(LoopOutcome::Stopped { .. }) => None,
            Err(error) => Some(error),
        }
    }
}
