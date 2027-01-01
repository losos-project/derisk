//! The Network page: whether the machine is online, each wired port, the
//! Wi-Fi networks in range and the ones joined before.
//!
//! First-boot setup joins one network through NetworkManager and saves it;
//! this page is where every one after it is joined, and where a saved one
//! is forgotten. It draws from the same thread the setup's Network page does
//! ([`derisk_install::wifi`]), started when the page is first shown, and
//! applies at once, like the Sign-in page, since none of it is derisk's own
//! setting: NetworkManager keeps the connections itself. So is encrypted
//! DNS, LosOS's ad blocker's setting ([`crate::encrypted_dns`]).

use derisk_install::{network::Network, wifi::Status};
use derisk_words::t;

/// The line at the top of the page.
#[must_use]
pub fn headline(status: &Status) -> String {
    if let Some(name) = &status.joining {
        t!("Joining %{name}…", name)
    } else if status.online {
        match &status.connected {
            Some(name) => t!("Online, through %{name}", name),
            None => t!("Online").to_owned(),
        }
    } else {
        t!("Not connected").to_owned()
    }
}

/// What a network's row says under its name.
#[must_use]
pub fn detail(network: &Network, status: &Status) -> String {
    let mut parts = vec![signal(network.signal), network.security.label()];
    if status.connected.as_deref() == Some(network.name().as_str()) {
        parts.insert(0, t!("Connected"));
    } else if status.saved(&network.ssid).is_some() {
        parts.insert(0, t!("Saved"));
    }
    parts.join(" · ")
}

/// Signal strength, 0 to 100, in words, at the setup pages' bars. Those
/// are block characters, which the Settings app's font does not have.
fn signal(signal: u8) -> &'static str {
    match signal {
        81.. => t!("Strong signal"),
        56.. => t!("Good signal"),
        31.. => t!("Fair signal"),
        _ => t!("Weak signal"),
    }
}
