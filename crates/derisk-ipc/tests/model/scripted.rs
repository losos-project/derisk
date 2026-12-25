//! A server that answers from a script.

use std::collections::VecDeque;

use derisk_ipc::model::{Config, Reply, Server, ServerError, ToolCall, ToolSpec};
use serde_json::Value;

/// A server that answers from a script and remembers what it was sent.
#[derive(Default)]
pub(super) struct Scripted {
    answers: VecDeque<Result<Reply, ServerError>>,
    /// The messages of each request, as the provider would send them
    /// (without the system prompt, which the transport carries).
    pub(super) sent: Vec<Vec<Value>>,
    /// `(model, tool count)` per request.
    pub(super) asked: Vec<(String, usize)>,
    pub(super) pulled: Vec<String>,
}

impl Scripted {
    pub(super) fn new(answers: impl IntoIterator<Item = Result<Reply, ServerError>>) -> Self {
        Self {
            answers: answers.into_iter().collect(),
            ..Self::default()
        }
    }
}

pub(super) fn says(text: &str) -> Result<Reply, ServerError> {
    Ok(Reply {
        text: text.to_owned(),
        ..Reply::default()
    })
}

/// A reply calling `calls`, with the arguments as the raw JSON strings the
/// wire reassembles them into; `null` stands for a model that sent none.
pub(super) fn calls(calls: &[(&str, Value)]) -> Result<Reply, ServerError> {
    Ok(Reply {
        calls: calls
            .iter()
            .enumerate()
            .map(|(i, (name, args))| ToolCall {
                id: format!("call_{i}"),
                name: (*name).to_owned(),
                arguments: match args {
                    Value::Null => String::new(),
                    other => other.to_string(),
                },
            })
            .collect(),
        ..Reply::default()
    })
}

impl Server for Scripted {
    fn chat(
        &mut self,
        config: &Config,
        tools: &[ToolSpec],
        messages: &[Value],
    ) -> Result<Reply, ServerError> {
        self.sent.push(messages.to_vec());
        self.asked.push((config.model.clone(), tools.len()));
        self.answers
            .pop_front()
            .unwrap_or_else(|| Err(ServerError::Other("script ran out".into())))
    }

    fn pull(&mut self, model: &str, progress: &mut dyn FnMut(f32)) -> Result<(), String> {
        self.pulled.push(model.to_owned());
        progress(0.5);
        progress(1.0);
        Ok(())
    }
}
