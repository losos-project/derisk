//! The model server over HTTP.

use derisk_nearest::Nearest;
use derisk_words::t;
use serde_json::{Value, json};
use tinycode::provider::{Reply, ToolSpec};

use super::{
    Config, SYSTEM,
    converse::{Server, ServerError, WIRE},
};

/// The OpenAI-compatible server at a [`Config`]'s address, over HTTP:
/// tinycode's provider for the conversation, and Ollama's `/api/pull` for
/// the first download. The address is the server's root, as Settings ›
/// Assistant has always held it; `/v1` is this client's to add.
pub struct Http {
    url: String,
}

impl Http {
    /// A client for the server at `url`.
    #[must_use]
    pub fn new(url: &str) -> Self {
        Self {
            url: url.trim_end_matches('/').to_owned(),
        }
    }

    fn unreachable(&self, e: impl std::fmt::Display) -> String {
        t!(
            "Can't reach the model server at %{url}: %{error}",
            url = self.url,
            error = e
        )
    }
}

/// The message in a server's error body (OpenAI's `error.message`,
/// Ollama's `error`), or the whole body.
fn server_error(body: &str) -> String {
    serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|v| {
            [&v["error"]["message"], &v["error"]]
                .iter()
                .find_map(|e| e.as_str().map(str::to_owned))
        })
        .unwrap_or_else(|| body.trim().to_owned())
}

impl Server for Http {
    fn chat(
        &mut self,
        config: &Config,
        tools: &[ToolSpec],
        messages: &[Value],
    ) -> Result<Reply, ServerError> {
        tinycode::provider::stream(
            WIRE,
            // Ollama takes any key; a server that wants one is the
            // person's to front with a proxy, as before.
            "",
            &config.model,
            &format!("{}/v1", self.url),
            SYSTEM,
            tools,
            messages,
            "",
            // Small models wander at the default temperature: the tools
            // are deterministic work, not prose.
            Some(0.0),
            |_| {},
        )
        .map_err(|e| {
            // The provider says "HTTP <status> from <url>: <body>" for an
            // answered error and passes the transport's text through
            // otherwise. Ollama answers 404 with "model ... not found"
            // when it lacks the model, which the download then fixes.
            let text = e.to_string();
            match text.strip_prefix("HTTP ") {
                Some(rest) if rest.starts_with("404") && rest.contains("not found") => {
                    ServerError::Missing
                }
                Some(rest) => ServerError::Other(t!(
                    "The model server said: %{body}",
                    body = server_error(rest.split_once(": ").map_or(rest, |(_, body)| body))
                )),
                None => ServerError::Other(self.unreachable(&text)),
            }
        })
    }

    fn pull(&mut self, model: &str, progress: &mut dyn FnMut(f32)) -> Result<(), String> {
        use std::io::BufRead;

        // A 4xx carries Ollama's explanation in its body, so a status is not
        // an error here.
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_connect(Some(std::time::Duration::from_secs(30)))
            .http_status_as_error(false)
            .build()
            .into();
        let mut response = match agent
            .post(&format!("{}/api/pull", self.url))
            .send_json(json!({"model": model, "stream": true}))
        {
            Ok(r) => r,
            Err(e) => return Err(self.unreachable(&e)),
        };
        if !response.status().is_success() {
            let body = response.body_mut().read_to_string().unwrap_or_default();
            return Err(t!(
                "Couldn't download %{model}: %{body}",
                model,
                body = server_error(&body)
            ));
        }
        // One JSON object per line; the layers come one after another, and
        // the weights are the big one, so the biggest layer yet is the
        // progress, and the small ones after it don't send it back to 0.
        let reader = std::io::BufReader::new(response.into_body().into_reader());
        let mut biggest = 0;
        for line in reader.lines() {
            let line =
                line.map_err(|e| t!("Couldn't download %{model}: %{error}", model, error = e))?;
            let Ok(status) = serde_json::from_str::<Value>(&line) else {
                continue;
            };
            if let Some(error) = status["error"].as_str() {
                return Err(t!("Couldn't download %{model}: %{error}", model, error));
            }
            if status["status"] == "success" {
                return Ok(());
            }
            if let (Some(total), Some(completed)) =
                (status["total"].as_u64(), status["completed"].as_u64())
                && total >= biggest.max(1)
            {
                biggest = total;
                let (completed, total): (f32, f32) = (completed.nearest(), total.nearest());
                progress(completed / total);
            }
        }
        Err(t!("Couldn't download %{model}: the server stopped", model))
    }
}
