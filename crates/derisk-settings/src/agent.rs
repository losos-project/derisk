//! The session's agent socket, from a thread.

#[cfg(not(target_family = "wasm"))]
mod socket;

#[cfg(not(target_family = "wasm"))]
pub(crate) use socket::Agent;

/// A browser page has no session to ask.
#[cfg(target_family = "wasm")]
pub(crate) enum Agent {}

#[cfg(target_family = "wasm")]
impl Agent {
    pub(crate) fn call(_request: &serde_json::Value) -> Result<serde_json::Value, String> {
        Err("no session".to_owned())
    }

    pub(crate) fn call_within(
        _patience: std::time::Duration,
        request: &serde_json::Value,
    ) -> Result<serde_json::Value, String> {
        Self::call(request)
    }
}
