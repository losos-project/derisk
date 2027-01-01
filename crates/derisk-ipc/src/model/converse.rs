//! The conversation: the server's turns, and the tools it calls in between.

use derisk_nearest::Nearest;
use derisk_words::t;
use serde_json::{Value, json};
use tinycode::provider::{
    Reply, ResultMsg, ToolCall, ToolSpec, assistant_message, tool_results_messages,
};

use super::{Config, tool::Tool, tools::tools};

/// The wire format and message shapes [`converse`] stores its history in.
pub(super) const WIRE: tinycode::config::ProviderKind = tinycode::config::ProviderKind::OpenAi;

/// Tool calls one request may make; a model that loops stops here.
pub const MAX_CALLS: usize = 12;

/// What running a tool came to.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Ran {
    /// It ran; what it returned, for the model.
    Done(String),
    /// It failed; why.
    Failed(String),
    /// The person did not allow it.
    Refused,
    /// The person stopped the request.
    Stopped,
}

/// The session's side of a request: running the tools and showing how
/// it goes.
pub trait Desktop {
    /// Runs `tool`, asking the person first when it needs approval.
    fn run(&mut self, tool: &Tool) -> Ran;
    /// Says what the model is doing ("Thinking…").
    fn working(&mut self, what: &str);
    /// Whether the person stopped the request.
    fn stopped(&self) -> bool;
}

/// Why the server did not answer.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ServerError {
    /// It does not have the model.
    Missing,
    /// Anything else, said for the person.
    Other(String),
}

/// An OpenAI-compatible server, with Ollama's download beside it.
pub trait Server {
    /// One assistant turn over `messages` (in [`WIRE`]'s shapes, without the system
    /// prompt, which the transport carries) with `tools` offered.
    ///
    /// # Errors
    /// When the server has no such model or does not answer.
    fn chat(
        &mut self,
        config: &Config,
        tools: &[ToolSpec],
        messages: &[Value],
    ) -> Result<Reply, ServerError>;
    /// Ollama's `POST /api/pull` for `model`, calling `progress` with the fraction
    /// done as it downloads.
    ///
    /// # Errors
    /// What went wrong, for the person: no server, or a download that failed.
    fn pull(&mut self, model: &str, progress: &mut dyn FnMut(f32)) -> Result<(), String>;
}

/// The arguments a call carries, parsed: a raw JSON string on the wire,
/// and empty when a model leaves them out.
fn arguments(call: &ToolCall) -> Value {
    serde_json::from_str(call.arguments.trim())
        .ok()
        .filter(Value::is_object)
        .unwrap_or_else(|| json!({}))
}

/// Carries out `request` with the model: asks the server, which may first download
/// the model, runs the tools it calls on `desktop`, and returns its answer.
///
/// # Errors
/// When the person stops it, the server fails, or it takes over [`MAX_CALLS`] calls.
pub fn converse(
    config: &Config,
    request: &str,
    server: &mut impl Server,
    desktop: &mut impl Desktop,
) -> Result<String, String> {
    let tools = tools();
    let mut messages = vec![json!({"role": "user", "content": request})];
    let mut made = 0;
    let mut pulled = false;
    loop {
        if desktop.stopped() {
            return Err(t!("Stopped.").to_owned());
        }
        desktop.working(t!("Thinking…"));
        let reply = match server.chat(config, &tools, &messages) {
            Ok(reply) => reply,
            Err(ServerError::Missing) if !pulled => {
                pulled = true;
                let model = &config.model;
                desktop.working(&t!("Downloading %{model}…", model));
                server.pull(model, &mut |done| {
                    let percent: u32 = (done * 100.0).nearest();
                    desktop.working(&t!("Downloading %{model}… %{percent}%", model, percent));
                })?;
                continue;
            }
            Err(ServerError::Missing) => {
                return Err(t!(
                    "%{url} has no model called %{model}",
                    url = config.url,
                    model = config.model
                ));
            }
            Err(ServerError::Other(e)) => return Err(e),
        };
        let content = reply.text.trim();
        if reply.calls.is_empty() {
            return Ok(if content.is_empty() {
                t!("Done.").to_owned()
            } else {
                content.to_owned()
            });
        }
        messages.push(assistant_message(WIRE, &reply));
        let mut results = Vec::new();
        for call in &reply.calls {
            made += 1;
            if made > MAX_CALLS {
                return Err(t!(
                    "Stopped after %{MAX_CALLS} steps without finishing.",
                    MAX_CALLS
                ));
            }
            let (ok, output) = match Tool::parse(&call.name, &arguments(call)) {
                Err(e) => (false, format!("Error: {e}")),
                Ok(tool) => match desktop.run(&tool) {
                    Ran::Done(text) => (true, text),
                    Ran::Failed(e) => (false, format!("Error: {e}")),
                    Ran::Refused => (
                        false,
                        "The person did not allow this. Don't try it again; \
                         tell them what you would have done."
                            .to_owned(),
                    ),
                    Ran::Stopped => return Err(t!("Stopped.").to_owned()),
                },
            };
            results.push(ResultMsg {
                id: call.id.clone(),
                ok,
                output,
            });
        }
        messages.extend(tool_results_messages(WIRE, &results));
    }
}
