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
//! Both run on a worker thread: the status asks Tor for a name to see
//! whether it is through, which takes a moment.

pub mod state;

use crate::admin::Unit;
use derisk_words::t;

/// The command that says where schizo mode stands.
pub const STATUS_ARGV: [&str; 2] = ["losos-schizo", "status"];

/// The command that turns schizo mode on or off.
#[must_use]
pub fn set_argv(on: bool) -> [String; 3] {
    Unit::instance("losos-schizo", if on { "on" } else { "off" }).start_argv()
}

/// Whether Tor is through, as `losos-schizo status` tells it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tor {
    /// Schizo mode is off.
    Off,
    /// On, and Tor has not answered yet.
    Connecting,
    /// On, and Tor answers.
    Connected,
}

/// Where schizo mode stands.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Status {
    /// Whether it is on.
    pub on: bool,
    /// The gateway machine's state (`running`, `shut off`), or `none` before it was first started.
    pub gateway: String,
    /// Whether Tor is through.
    pub tor: Tor,
}

/// Reads `losos-schizo status`: `mode=`, `gateway=` and `tor=` lines.
#[must_use]
pub fn parse_status(out: &str) -> Option<Status> {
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
    let tor = match field("tor").unwrap_or("off") {
        "connected" => Tor::Connected,
        "connecting" => Tor::Connecting,
        _ => Tor::Off,
    };
    Some(Status {
        on,
        gateway: field("gateway").unwrap_or("none").to_owned(),
        tor,
    })
}

/// The line under the switch.
#[must_use]
pub fn describe(status: &Status) -> &'static str {
    if !status.on {
        t!("Off. Connections go straight to the network.")
    } else if status.gateway != "running" {
        t!("On, but the Tor gateway is not running, so nothing can go out.")
    } else {
        match status.tor {
            Tor::Connected => t!("On. Every connection goes through Tor."),
            _ => t!("On. Connecting to Tor; nothing goes out until it is through."),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_status() {
        let status = parse_status("mode=on\ngateway=running\ntor=connected\n").unwrap();
        assert_eq!(
            status,
            Status {
                on: true,
                gateway: "running".into(),
                tor: Tor::Connected
            }
        );
        let off = parse_status("mode=off\ngateway=shut off\ntor=off\n").unwrap();
        assert!(!off.on);
        assert_eq!(off.gateway, "shut off");
        assert_eq!(parse_status("usage: …"), None);
    }

    #[test]
    fn says_why_nothing_goes_out() {
        let mut status = parse_status("mode=on\ngateway=shut off\ntor=connecting").unwrap();
        assert!(describe(&status).contains("nothing can go out"));
        status.gateway = "running".into();
        assert!(describe(&status).contains("Connecting"));
        status.tor = Tor::Connected;
        assert!(describe(&status).contains("through Tor"));
    }

    #[test]
    fn is_set_through_its_unit() {
        assert_eq!(
            set_argv(true),
            ["losos-system", "start", "losos-schizo@on.service"]
        );
        assert_eq!(
            set_argv(false),
            ["losos-system", "start", "losos-schizo@off.service"]
        );
    }
}
