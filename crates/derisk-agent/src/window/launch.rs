//! Opening the window.

use derisk_words::t;
use miette::Result;

use super::Agent;
use derisk_agent_core::store::Store;

/// Opens the Agent's window, on a new chat with `ask` typed in when it is
/// given, and returns when it closes.
///
/// # Errors
///
/// Returns an error when the Agent's store cannot be opened.
pub fn run(ask: Option<String>) -> Result<()> {
    let store = Store::open_default()?;
    derisk_gpui_kit::run_view(
        crate::APP_ID,
        t!("Agent"),
        (1440.0, 900.0),
        move |window, cx| Agent::new(store, ask, window, cx),
    );
    Ok(())
}
