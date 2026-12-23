//! Local Whisper STT client and strictly-local endpoint resolution.

use std::time::Duration;

use serde_json::Value;

use crate::skydive::{
    endpoint::InferenceSource,
    local::LocalHttp,
    vad::{SAMPLE_RATE, encode_wav_pcm16},
};

/// Configuration for local Whisper STT discovery.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SttConfig {
    /// Optional LosOS Box STT URL (e.g. `http://losos-box.local:8178/inference`).
    pub box_url: Option<String>,
    /// Primary on-device local Whisper URL.
    pub local_url: String,
    /// Whisper model name (for OpenAI-compatible `/v1/audio/transcriptions`).
    pub model: String,
    /// Optional bearer token for a private local server.
    pub api_key: Option<String>,
}

impl Default for SttConfig {
    fn default() -> Self {
        Self {
            box_url: None,
            local_url: "http://127.0.0.1:8178/inference".into(),
            model: "whisper-base.en".into(),
            api_key: None,
        }
    }
}

impl SttConfig {
    /// Loads STT endpoint settings from environment variables.
    #[must_use]
    pub fn from_env() -> Self {
        let mut cfg = Self::default();
        if let Ok(url) = std::env::var("LOSOS_BOX_STT_URL").or_else(|_| {
            std::env::var("LOSOS_BOX_URL")
                .map(|u| format!("{}/v1/audio/transcriptions", u.trim_end_matches('/')))
        }) && !url.trim().is_empty()
        {
            cfg.box_url = Some(url.trim().to_owned());
        }
        if let Ok(url) = std::env::var("DERISK_SKYDIVE_STT_URL")
            && !url.trim().is_empty()
        {
            cfg.local_url = url.trim().to_owned();
        }
        if let Ok(model) = std::env::var("DERISK_SKYDIVE_STT_MODEL")
            && !model.trim().is_empty()
        {
            cfg.model = model.trim().to_owned();
        }
        if let Ok(key) = std::env::var("DERISK_SKYDIVE_API_KEY")
            && !key.trim().is_empty()
        {
            cfg.api_key = Some(key);
        }
        cfg
    }
}

/// A resolved local Whisper STT endpoint.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SttEndpoint {
    /// LosOS Box or on-device loopback.
    pub source: InferenceSource,
    /// Full transcription POST URL.
    pub url: String,
    /// Model name passed in multipart form data.
    pub model: String,
    /// Optional bearer token.
    pub api_key: Option<String>,
}

/// Resolves a strictly-local STT endpoint, preferring a reachable LosOS Box
/// and falling back to on-device loopback (never a public cloud URL).
pub fn resolve_stt_endpoint<F>(config: &SttConfig, mut probe: F) -> Result<SttEndpoint, String>
where
    F: FnMut(&str) -> bool,
{
    if let Some(box_url) = &config.box_url {
        if !LocalHttp::reaches(box_url) {
            return Err(format!(
                "refusing non-local LosOS Box STT endpoint: {box_url}"
            ));
        }
        if probe(box_url) {
            return Ok(SttEndpoint {
                source: InferenceSource::LososBox,
                url: box_url.clone(),
                model: config.model.clone(),
                api_key: config.api_key.clone(),
            });
        }
    }
    if !LocalHttp::reaches(&config.local_url) {
        return Err(format!(
            "refusing non-local STT endpoint: {}",
            config.local_url
        ));
    }
    Ok(SttEndpoint {
        source: InferenceSource::OnDevice,
        url: config.local_url.clone(),
        model: config.model.clone(),
        api_key: config.api_key.clone(),
    })
}

/// Transcribes a 16 kHz mono PCM16 utterance into text.
pub trait VoiceTranscriber {
    /// Returns the recognized transcript (empty string if silence).
    fn transcribe_pcm16(&self, samples: &[i16]) -> Result<String, String>;
}

/// Multipart/form-data HTTP client for local `whisper-server` or
/// OpenAI-compatible `/v1/audio/transcriptions` endpoints.
#[derive(Clone, Debug)]
pub struct LocalWhisperClient {
    endpoint: SttEndpoint,
    timeout: Duration,
}

impl LocalWhisperClient {
    /// Creates a client targeting `endpoint`.
    #[must_use]
    pub fn new(endpoint: SttEndpoint) -> Self {
        Self {
            endpoint,
            timeout: Duration::from_secs(30),
        }
    }
}

impl VoiceTranscriber for LocalWhisperClient {
    fn transcribe_pcm16(&self, samples: &[i16]) -> Result<String, String> {
        let wav = encode_wav_pcm16(samples, SAMPLE_RATE);
        let boundary = "----deriskSkydiveVoiceBoundary";
        let form = [
            format!("--{boundary}"),
            "Content-Disposition: form-data; name=\"model\"".to_owned(),
            String::new(),
            self.endpoint.model.clone(),
            format!("--{boundary}"),
            "Content-Disposition: form-data; name=\"file\"; filename=\"audio.wav\"".to_owned(),
            "Content-Type: audio/wav".to_owned(),
            "\r\n".to_owned(),
        ];
        let mut body = form.join("\r\n").into_bytes();
        body.extend_from_slice(&wav);
        body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());

        let agent = LocalHttp::client(self.timeout);
        let mut req = agent.post(&self.endpoint.url).header(
            "Content-Type",
            &format!("multipart/form-data; boundary={boundary}"),
        );
        if let Some(key) = &self.endpoint.api_key {
            req = req.header("Authorization", &format!("Bearer {key}"));
        }
        let mut resp = req
            .send(body.as_slice())
            .map_err(|e| format!("No speech recognition at {}: {e}", self.endpoint.url))?;
        if !resp.status().is_success() {
            return Err(format!("Speech recognition answered {}", resp.status()));
        }
        let parsed: Value = resp
            .body_mut()
            .read_json()
            .map_err(|e| format!("local Whisper returned invalid JSON: {e}"))?;
        let text = parsed.get("text").and_then(Value::as_str);
        let text = text.unwrap_or_default().trim();
        // Whisper describes what is no speech: [BLANK_AUDIO], (music).
        let sound = text.starts_with(['[', '(']) && text.ends_with([']', ')']);
        Ok(if sound { "" } else { text }.to_owned())
    }
}
