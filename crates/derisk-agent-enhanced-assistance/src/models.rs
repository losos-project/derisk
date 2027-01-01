//! Getting the model onto its server.

use derisk_words::t;
use std::{
    io::{BufRead as _, BufReader},
    time::Duration,
};

use serde_json::{Value, json};

use crate::{endpoint::LocalEndpoint, local::LocalHttp};

/// The models of the server at an endpoint.
pub(super) struct Models<'a>(pub(super) &'a LocalEndpoint);

impl Models<'_> {
    /// Has Ollama download the model unless it is there, calling `say` with
    /// how far that is. Another server has the models it was started with.
    pub(super) fn fetch(&self, say: &dyn Fn(&str)) -> Result<(), String> {
        if self.has_it()? {
            return Ok(());
        }
        let LocalEndpoint {
            base_url, model, ..
        } = self.0;
        say(&t!("Downloading %{model}…", model));
        let root = base_url.trim_end_matches("/v1");
        let mut response = LocalHttp::client(Duration::from_hours(12))
            .post(&format!("{root}/api/pull"))
            .send_json(json!({"model": model, "stream": true}))
            .map_err(|e| t!("Couldn't download %{model}: %{error}", model, error = e))?;
        if response.status() == 404 {
            return Ok(());
        }
        let (mut biggest, mut told) = (1, None);
        for line in BufReader::new(response.body_mut().as_reader()).lines() {
            let line =
                line.map_err(|e| t!("Couldn't download %{model}: %{error}", model, error = e))?;
            let status: Value = serde_json::from_str(&line).unwrap_or_default();
            if let Some(error) = status["error"].as_str() {
                return Err(t!("Couldn't download %{model}: %{error}", model, error));
            }
            if status["status"] == "success" {
                return Ok(());
            }
            // The layers come one after another, and the biggest is the model.
            if let (Some(total), Some(done)) =
                (status["total"].as_u64(), status["completed"].as_u64())
                && total >= biggest
            {
                biggest = total;
                let percent = done * 100 / total;
                if told.replace(percent) != Some(percent) {
                    say(&t!("Downloading %{model}… %{percent}%", model, percent));
                }
            }
        }
        Err(t!("Couldn't download %{model}: the server stopped", model))
    }

    fn has_it(&self) -> Result<bool, String> {
        let url = format!("{}/models", self.0.base_url);
        let mut request = LocalHttp::client(Duration::from_secs(10)).get(&url);
        if let Some(key) = &self.0.api_key {
            request = request.header("Authorization", &format!("Bearer {key}"));
        }
        let list: Value = request
            .call()
            .map_err(|e| {
                t!(
                    "No model server at %{base_url}: %{error}",
                    base_url = self.0.base_url,
                    error = e
                )
            })?
            .body_mut()
            .read_json()
            .unwrap_or_default();
        let wanted = &self.0.model;
        let mut ids = list["data"].as_array().into_iter().flatten();
        Ok(ids.any(|one| {
            let id = one["id"].as_str().unwrap_or_default();
            id == wanted || id.strip_suffix(":latest") == Some(wanted)
        }))
    }
}
