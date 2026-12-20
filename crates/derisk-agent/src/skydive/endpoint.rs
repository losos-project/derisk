//! Strictly local inference endpoint resolution: prefers a configured
//! LosOS Box on the local network and falls back to on-device localhost.

use std::time::Duration;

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

/// Configuration for local endpoint discovery.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EndpointConfig {
    /// Optional LosOS Box base URL (e.g. `http://losos-box.local:11434/v1`).
    pub box_url: Option<String>,
    /// Primary on-device base URL (default: `http://127.0.0.1:11434/v1`).
    pub local_url: String,
    /// Secondary on-device fallback (default: `http://127.0.0.1:8080/v1`).
    pub fallback_local_url: String,
    /// Vision-language model name.
    pub model: String,
    /// Optional local server API key.
    pub api_key: Option<String>,
}

impl Default for EndpointConfig {
    fn default() -> Self {
        Self {
            box_url: None,
            local_url: "http://127.0.0.1:11434/v1".into(),
            fallback_local_url: "http://127.0.0.1:8080/v1".into(),
            model: "qwen2.5vl:7b".into(),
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
        if let Ok(url) =
            std::env::var("DERISK_SKYDIVE_LOCAL_URL").or_else(|_| std::env::var("OLLAMA_HOST"))
            && !url.trim().is_empty()
        {
            cfg.local_url = normalize_v1_url(&url);
        }
        if let Ok(model) = std::env::var("DERISK_SKYDIVE_MODEL")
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

/// Returns `true` only when `url` targets loopback, a private LAN/tailnet IP,
/// or a local mDNS/LAN hostname (never a public cloud API).
#[must_use]
pub fn is_local_or_private_url(url: &str) -> bool {
    let Some(rest) = url
        .strip_prefix("http://")
        .or_else(|| url.strip_prefix("https://"))
    else {
        return false;
    };
    let authority = rest.split('/').next().unwrap_or("");
    let host = if authority.starts_with('[') {
        authority
            .trim_start_matches('[')
            .split(']')
            .next()
            .unwrap_or("")
    } else {
        authority.split(':').next().unwrap_or("")
    }
    .to_ascii_lowercase();

    if host.is_empty() {
        return false;
    }
    if matches!(host.as_str(), "localhost" | "127.0.0.1" | "::1")
        || host.ends_with(".local")
        || host.ends_with(".lan")
        || host.ends_with(".box")
        || host.ends_with(".internal")
    {
        return true;
    }
    let parts: Vec<u8> = host.split('.').filter_map(|p| p.parse().ok()).collect();
    parts.len() == 4
        && matches!(
            (parts[0], parts[1]),
            (127, _) | (10, _) | (192, 168) | (172, 16..=31) | (100, 64..=127)
        )
}

/// Probes whether an OpenAI-compatible local endpoint answers `GET /models`.
#[must_use]
pub fn http_probe(base_url: &str) -> bool {
    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_millis(800)))
        .build()
        .new_agent();
    agent.get(&format!("{base_url}/models")).call().is_ok()
}

/// Resolves the active local endpoint using `probe`, preferring a reachable
/// LosOS Box and falling back strictly to on-device loopback.
pub fn resolve_endpoint<F>(config: &EndpointConfig, mut probe: F) -> Result<LocalEndpoint, String>
where
    F: FnMut(&str) -> bool,
{
    if let Some(raw_box) = &config.box_url {
        let url = normalize_v1_url(raw_box);
        if !is_local_or_private_url(&url) {
            return Err(format!("refusing non-local LosOS Box endpoint: {url}"));
        }
        if probe(&url) {
            return Ok(LocalEndpoint {
                source: InferenceSource::LososBox,
                base_url: url,
                model: config.model.clone(),
                api_key: config.api_key.clone(),
            });
        }
    }
    let primary = normalize_v1_url(&config.local_url);
    if !is_local_or_private_url(&primary) {
        return Err(format!("refusing non-local inference endpoint: {primary}"));
    }
    let chosen = if probe(&primary) {
        primary
    } else {
        let fallback = normalize_v1_url(&config.fallback_local_url);
        if is_local_or_private_url(&fallback) && probe(&fallback) {
            fallback
        } else {
            primary
        }
    };
    Ok(LocalEndpoint {
        source: InferenceSource::OnDevice,
        base_url: chosen,
        model: config.model.clone(),
        api_key: config.api_key.clone(),
    })
}
