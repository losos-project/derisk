//! Noticing an action of Settings that never finishes. A page shows work
//! in progress as a spinner and the work's label. Once the
//! same work has run for [`AFTER`], the line says so and, where this system
//! sends reports, offers to report it.
//!
//! Settings runs inside the session, so it asks the session over the agent
//! socket, the way any program would: `state` says whether reports can be
//! sent (`can_report`), and `report_stuck` shows the report. The session
//! writes it, with this process's journal, and nothing is sent unless the
//! person sends it.

use std::time::Duration;

/// How long an action may take before it is called stuck. Bluetooth
/// pairing and a backup's first contact with its box both finish well
/// within it.
pub const AFTER: Duration = Duration::from_secs(30);

/// The app ID reports name.
#[cfg(not(target_family = "wasm"))]
const APP: &str = "org.derisk.settings";

/// Whether the session sends reports. It asks over the agent socket, so
/// call it off the UI thread.
#[must_use]
#[cfg(not(target_family = "wasm"))]
pub fn can_report() -> bool {
    crate::agent::Agent::call(&serde_json::json!({"method": "state"}))
        .ok()
        .and_then(|state| state["can_report"].as_bool())
        .unwrap_or(false)
}

/// Asks the session to show the report of `label`, `seconds` in.
#[cfg(not(target_family = "wasm"))]
pub fn report(label: &str, seconds: u64) {
    let request = serde_json::json!({
        "method": "dispatch",
        "actions": [{
            "action": "report_stuck",
            "app": APP,
            "label": label,
            "seconds": seconds,
            "pid": std::process::id(),
        }],
    });
    // The session just said it sends reports, so this goes through but for
    // a session that is gone, which has nowhere to show the report anyway.
    std::thread::spawn(move || {
        let _ = crate::agent::Agent::call(&request);
    });
}

/// Asks the session to show the report of a stuck job: none to ask here.
#[cfg(target_family = "wasm")]
pub fn report(_label: &str, _seconds: u64) {}

/// A browser page has no session to ask.
#[must_use]
#[cfg(target_family = "wasm")]
pub fn can_report() -> bool {
    false
}
