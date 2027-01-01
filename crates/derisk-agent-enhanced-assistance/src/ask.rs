//! Asking a model over HTTP, and hearing its reply as it is written.

use derisk_words::t;
use std::{
    io::{BufRead as _, BufReader},
    sync::mpsc::Sender,
};

use serde_json::Value;

use crate::{
    endpoint::LocalEndpoint, protocol::EnhancedAssistanceStep, screen::Screen, stream::StepStream,
};

/// One question to the model at `endpoint`, over `call`.
pub(super) struct Question {
    pub(super) endpoint: LocalEndpoint,
    pub(super) call: ureq::Agent,
    pub(super) body: Value,
    pub(super) screen: Screen,
}

impl Question {
    /// Sends the steps of the reply to `answers`, and at last what went
    /// wrong if something did.
    pub(super) fn ask(&self, answers: &Sender<Result<EnhancedAssistanceStep, String>>) {
        // A server that ignores `response_format` may need a second try.
        let steps = self
            .hear(answers)
            .and_then(|reply| reply.finish().or_else(|_| self.hear(answers)?.finish()));
        match steps {
            Ok(steps) => steps
                .into_iter()
                .for_each(|step| drop(answers.send(Ok(step)))),
            Err(why) => drop(answers.send(Err(why))),
        }
    }

    fn hear(
        &self,
        answers: &Sender<Result<EnhancedAssistanceStep, String>>,
    ) -> Result<StepStream, String> {
        let base = &self.endpoint.base_url;
        let mut request = self.call.post(&format!("{base}/chat/completions"));
        if let Some(key) = &self.endpoint.api_key {
            request = request.header("Authorization", &format!("Bearer {key}"));
        }
        let mut response = request.send_json(&self.body).map_err(|e| {
            t!(
                "The model at %{base} did not answer: %{error}",
                base,
                error = e
            )
        })?;
        let odd = |e: &dyn std::fmt::Display| {
            t!(
                "The model at %{base} answered oddly: %{error}",
                base,
                error = e
            )
        };
        let mut reply = StepStream::new(self.screen);
        let kind = response.headers().get("Content-Type");
        if !kind.is_some_and(|kind| kind.as_bytes().starts_with(b"text/event-stream")) {
            let whole: Value = response.body_mut().read_json().map_err(|e| odd(&e))?;
            Self::take(&self.said(&whole, "message")?, &mut reply, answers);
            return Ok(reply);
        }
        for line in BufReader::new(response.body_mut().as_reader()).lines() {
            let line = line.map_err(|e| odd(&e))?;
            let Some(data) = line.strip_prefix("data:").map(str::trim) else {
                continue;
            };
            if data == "[DONE]" {
                break;
            }
            let piece: Value = serde_json::from_str(data).map_err(|e| odd(&e))?;
            Self::take(&self.said(&piece, "delta")?, &mut reply, answers);
        }
        Ok(reply)
    }

    fn take(
        piece: &str,
        reply: &mut StepStream,
        answers: &Sender<Result<EnhancedAssistanceStep, String>>,
    ) {
        for step in reply.push(piece) {
            let _ = answers.send(Ok(step));
        }
    }

    /// What `reply` says in its `part`, which may be nothing.
    fn said(&self, reply: &Value, part: &str) -> Result<String, String> {
        if let Some(why) = reply.get("error") {
            let why = why["message"].as_str().or(why.as_str());
            let base = &self.endpoint.base_url;
            return Err(t!(
                "The model at %{base} failed: %{why}",
                base,
                why = why.unwrap_or(t!("it does not say why"))
            ));
        }
        let content = &reply["choices"][0][part]["content"];
        Ok(content.as_str().unwrap_or_default().to_owned())
    }
}
