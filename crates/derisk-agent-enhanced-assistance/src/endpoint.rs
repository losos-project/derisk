//! Strictly local inference endpoint resolution: prefers a configured
//! LosOS Box on the local network and falls back to on-device localhost.

use crate::local::LocalHttp;

/// Where local vision-language inference is served.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InferenceSource {
    /// A LosOS Box reachable on the local network or private tailnet.
    LososBox,
    /// An on-device inference server running on loopback.
    OnDevice,
}

/// A resolved local OpenAI-compatible inference endpoint.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LocalEndpoint {
    /// Whether this endpoint is a LosOS Box or on-device loopback.
    pub source: InferenceSource,
    /// Normalized base URL ending with `/v1` (no trailing slash).
    pub base_url: String,
    /// Vision-language model identifier.
    pub model: String,
    /// Optional bearer token for a private local server.
    pub api_key: Option<String>,
}

impl LocalEndpoint {
    /// Whether it is on another computer. A box is, also at the end of a
    /// tunnel that begins on this one.
    #[must_use]
    pub fn is_remote(&self) -> bool {
        self.source == InferenceSource::LososBox || !LocalHttp::is_here(&self.base_url)
    }
}

/// Configuration for local endpoint discovery.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EndpointConfig {
    /// Optional LosOS Box base URL (e.g. `https://losos-box.local/v1`).
    pub box_url: Option<String>,
    /// The on-device base URL (default: `http://127.0.0.1:11434/v1`).
    pub local_url: String,
    /// Vision-language model name. It has to place things on a scale of 0 to
    /// 1000 across the screen, as Qwen3-VL does.
    pub model: String,
    /// Optional local server API key.
    pub api_key: Option<String>,
}

impl Default for EndpointConfig {
    fn default() -> Self {
        Self {
            box_url: None,
            local_url: "http://127.0.0.1:11434/v1".into(),
            model: "qwen3-vl:4b-instruct".into(),
            api_key: None,
        }
    }
}

impl EndpointConfig {
    /// Reads local endpoint settings from environment variables.
    #[must_use]
    pub fn from_env() -> Self {
        let mut cfg = Self::default();
        if let Ok(url) =
            std::env::var("LOSOS_BOX_VLM_URL").or_else(|_| std::env::var("LOSOS_BOX_URL"))
            && !url.trim().is_empty()
        {
            cfg.box_url = Some(normalize_v1_url(&url));
        }
        if let Ok(url) = std::env::var("DERISK_ENHANCED_ASSISTANCE_LOCAL_URL")
            .or_else(|_| std::env::var("OLLAMA_HOST"))
            && !url.trim().is_empty()
        {
            cfg.local_url = normalize_v1_url(&url);
        }
        if let Ok(model) = std::env::var("DERISK_ENHANCED_ASSISTANCE_MODEL")
            && !model.trim().is_empty()
        {
            model.trim().clone_into(&mut cfg.model);
        }
        if let Ok(key) = std::env::var("DERISK_ENHANCED_ASSISTANCE_API_KEY")
            && !key.trim().is_empty()
        {
            cfg.api_key = Some(key);
        }
        cfg
    }
}

/// Normalizes a base URL so it uses `http://` if needed and ends with `/v1`.
#[must_use]
pub fn normalize_v1_url(raw: &str) -> String {
    let trimmed = raw.trim().trim_end_matches('/');
    let with_scheme = if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        trimmed.to_owned()
    } else {
        format!("http://{trimmed}")
    };
    if with_scheme.ends_with("/v1") {
        with_scheme
    } else {
        format!("{with_scheme}/v1")
    }
}

/// Probes whether an OpenAI-compatible local endpoint answers `GET /models`.
#[must_use]
pub fn http_probe(base_url: &str) -> bool {
    LocalHttp::answers(&format!("{base_url}/models"))
}

/// Resolves the active local endpoint using `probe`: the LosOS Box if it
/// answers, else the server set up on this computer.
///
/// # Errors
/// When [`LocalHttp::check`] refuses an address.
pub fn resolve_endpoint<F>(config: &EndpointConfig, mut probe: F) -> Result<LocalEndpoint, String>
where
    F: FnMut(&str) -> bool,
{
    if let Some(raw_box) = &config.box_url {
        let url = normalize_v1_url(raw_box);
        LocalHttp::check(&url)?;
        if probe(&url) {
            return Ok(LocalEndpoint {
                source: InferenceSource::LososBox,
                base_url: url,
                model: config.model.clone(),
                api_key: config.api_key.clone(),
            });
        }
    }
    // No other address is tried: any program may listen on a port nobody named.
    let base_url = normalize_v1_url(&config.local_url);
    LocalHttp::check(&base_url)?;
    Ok(LocalEndpoint {
        source: InferenceSource::OnDevice,
        base_url,
        model: config.model.clone(),
        api_key: config.api_key.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::{EndpointConfig, InferenceSource, resolve_endpoint};

    #[test]
    fn endpoint_prefers_losos_box_and_falls_back_to_on_device_never_cloud() {
        let mut cfg = EndpointConfig {
            box_url: Some("https://losos-box.local:11434".into()),
            ..EndpointConfig::default()
        };
        let ep = resolve_endpoint(&cfg, |url| url.contains("losos-box.local")).unwrap();
        assert_eq!(ep.source, InferenceSource::LososBox);
        assert!(ep.is_remote());
        assert_eq!(ep.base_url, "https://losos-box.local:11434/v1");

        // Also when only something on another port of this computer answers.
        let fallback = resolve_endpoint(&cfg, |url| url.contains("127.0.0.1:8080")).unwrap();
        assert_eq!(fallback.source, InferenceSource::OnDevice);
        assert!(!fallback.is_remote());
        assert_eq!(fallback.base_url, "http://127.0.0.1:11434/v1");

        for refused in ["https://api.example.com/v1", "http://losos-box.local:11434"] {
            cfg.box_url = Some(refused.into());
            assert!(resolve_endpoint(&cfg, |_| true).is_err(), "{refused}");
        }
        cfg.box_url = None;
        cfg.local_url = "http://192.168.1.20:11434".into();
        assert!(resolve_endpoint(&cfg, |_| true).is_err());
        cfg.local_url = "https://192.168.1.20".into();
        assert!(resolve_endpoint(&cfg, |_| true).unwrap().is_remote());
    }
}
