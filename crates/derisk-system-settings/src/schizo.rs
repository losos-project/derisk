//! Schizo mode, at the top of the Network page: every connection this
//! machine and its machines make goes through Tor, by way of a gateway
//! machine of the OS's own, or does not go at all.
//!
//! It is LosOS's, not derisk's: `losos-schizo status` says where it
//! stands, and starting `losos-schizo@on.service` or `@off.service`
//! through `losos-system` turns it on or off, after an administrator
//! authenticates (LosOS's nixos/modules/schizo.nix). A system without
//! the command has no such mode, and the page shows nothing of it.
//!
//! Each runs on a worker thread: the status asks Tor for a name to see
//! whether it is through, which takes a moment.

pub mod exit;
pub mod state;
pub mod step;
mod steps;

use derisk_words::t;

use crate::admin::Unit;

/// The command that says where schizo mode stands.
pub const STATUS_ARGV: [&str; 2] = ["losos-schizo", "status"];

/// The command that turns schizo mode on or off.
#[must_use]
pub fn set_argv(on: bool) -> [String; 3] {
    Unit::instance("losos-schizo", if on { "on" } else { "off" }).start_argv()
}

/// Whether Tor is through, as `losos-schizo status` tells it.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Tor {
    /// Schizo mode is off.
    #[default]
    Off,
    /// On, and Tor has not answered yet.
    Connecting,
    /// On, and Tor answers.
    Connected,
}

/// How a part of schizo mode is.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Part {
    /// It does not run, and nothing is about to start it.
    Off,
    /// It is starting.
    Starting,
    /// It is in place.
    On,
}

impl Part {
    fn read(said: &str) -> Self {
        match said {
            "on" | "running" => Self::On,
            "starting" => Self::Starting,
            _ => Self::Off,
        }
    }
}

/// Where schizo mode stands. What an older LosOS does not say is `None`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Status {
    /// Whether it is on.
    pub on: bool,
    /// The gateway machine.
    pub gateway: Part,
    /// Whether Tor is through.
    pub tor: Tor,
    /// What keeps everything from going out any other way.
    kill_switch: Option<Part>,
    /// What sends connections to the gateway.
    route: Option<Part>,
    /// Whether the gateway has started and answers.
    booted: Option<bool>,
    /// Whether it runs without hardware virtualization, which is slow.
    emulated: bool,
    /// How much of its start Tor has done, in percent.
    progress: Option<u8>,
    /// Tor's word for what holds it up, such as `NOROUTE`.
    problem: Option<String>,
    /// Whether the kernel takes its stricter settings at the next start.
    restart: bool,
}

impl Status {
    /// Reads `losos-schizo status`: lines of `key=value`, `mode=` first.
    #[must_use]
    pub fn read(out: &str) -> Option<Self> {
        let field = |key: &str| {
            out.lines()
                .find_map(|line| line.strip_prefix(key)?.strip_prefix('='))
                .map(str::trim)
        };
        let on = match field("mode")? {
            "on" => true,
            "off" => false,
            _ => return None,
        };
        let tor = match field("tor") {
            Some("connected") => Tor::Connected,
            Some("connecting") => Tor::Connecting,
            _ => Tor::Off,
        };
        Some(Self {
            on,
            gateway: field("gateway").map_or(Part::Off, Part::read),
            tor,
            kill_switch: field("kill-switch").map(Part::read),
            route: field("route").map(Part::read),
            // A gateway that is not running has not answered either.
            booted: field("kill-switch").map(|_| field("booted") == Some("yes")),
            emulated: field("emulated") == Some("yes"),
            progress: field("tor-progress").and_then(|percent| percent.parse().ok()),
            problem: field("tor-problem").map(str::to_owned),
            restart: field("kernel") == Some("restart"),
        })
    }

    /// The line under the switch.
    #[must_use]
    pub fn describe(&self) -> &'static str {
        match (self.on, self.gateway, self.tor) {
            (false, ..) => t!("Off. Connections go straight to the network."),
            (true, Part::Off, _) => {
                t!("On, but the Tor gateway is not running, so nothing can go out.")
            }
            (true, _, Tor::Connected) => t!("On. Every connection goes through Tor."),
            (true, ..) => t!("On. Connecting to Tor; nothing goes out until it is through."),
        }
    }
}

#[cfg(test)]
mod tests;
