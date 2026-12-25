//! What the palette's assistant hands to a language model, and where.

/// The palette's assistant: requests its own rules don't follow go to a
/// language model on an OpenAI-compatible server (Ollama's `/v1` is one),
/// which works through the desktop's tools.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AssistantPrefs {
    /// Send requests the rules don't follow to the model.
    pub use_model: bool,
    /// The server's address (see [`model_server_url`]); the OS runs Ollama
    /// on this computer at the default.
    pub url: String,
    /// The model's name on that server (see [`model_name`]); Ollama
    /// downloads it the first time it is asked for.
    pub model: String,
}

impl AssistantPrefs {
    /// Ollama on this computer, where LosOS runs it as a system service.
    pub const DEFAULT_URL: &str = "http://localhost:11434";
    /// Qwen3 4B Instruct (2507), 2.5 GB: of the small models Ollama
    /// offers, the one that followed derisk's tools most reliably when they
    /// were compared, and Apache-2.0.
    pub const DEFAULT_MODEL: &str = "qwen3:4b-instruct";
}

impl Default for AssistantPrefs {
    fn default() -> Self {
        Self {
            use_model: true,
            url: Self::DEFAULT_URL.to_owned(),
            model: Self::DEFAULT_MODEL.to_owned(),
        }
    }
}

/// Whether `url` can be the model server's address: http(s), with a host
/// and no whitespace. Plain http is allowed because Ollama serves it, on
/// this computer or on another one the person runs.
#[must_use]
pub fn model_server_url(url: &str) -> bool {
    !url.chars().any(|c| c.is_whitespace() || c.is_control())
        && ["https://", "http://"].iter().any(|scheme| {
            url.strip_prefix(scheme)
                .is_some_and(|rest| !rest.is_empty() && !rest.starts_with('/'))
        })
}

/// Whether `name` can name a model, as Ollama spells them
/// (`qwen3:4b-instruct`, `hf.co/org/model:Q4_K_M`): printable, no
/// whitespace, at most 200 bytes.
#[must_use]
pub fn model_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 200
        && name
            .chars()
            .all(|c| c.is_ascii_graphic() && c != '"' && c != '\\')
}
