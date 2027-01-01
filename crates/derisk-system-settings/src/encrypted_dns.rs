//! Encrypted DNS, on the Network page: whether this computer looks names up
//! over DNS over HTTPS and DNS over TLS.
//!
//! It is LosOS's ad blocker's, not derisk's: `losos-adblock encrypted-dns
//! status` says where it stands, and starting
//! `losos-adblock-encrypted-dns@on.service` or `@off` through `losos-system`
//! sets it, after an administrator authenticates (LosOS's
//! nixos/modules/adblock.nix, docs/adblock.md). A system without the command
//! has no such setting, and the page shows nothing of it.
//!
//! Both run on a worker thread, so a slow polkit prompt never holds a
//! frame.

pub mod state;

use crate::admin::Unit;
use derisk_words::t;

/// The command that says where encrypted DNS stands.
pub const STATUS_ARGV: [&str; 3] = ["losos-adblock", "encrypted-dns", "status"];

/// What encrypted DNS is set to.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mode {
    /// Names over HTTPS or TLS, except while a captive portal is in the way.
    On,
    /// Names over HTTPS or TLS, or not at all. Set from a terminal: Settings
    /// shows it as on, and leaves it until it is switched off.
    Strict,
    /// Names to the network's own server in plain text.
    Off,
}

impl Mode {
    /// Whether names go out encrypted, strictly or not.
    #[must_use]
    pub fn is_on(self) -> bool {
        self != Mode::Off
    }
}

/// The command that turns it on or off.
#[must_use]
pub fn set_argv(on: bool) -> [String; 3] {
    let mode = if on { "on" } else { "off" };
    Unit::instance("losos-adblock-encrypted-dns", mode).start_argv()
}

/// Where encrypted DNS stands.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Status {
    /// What it is set to.
    pub mode: Mode,
    /// Set aside because schizo mode, a VPN or an edge decides where names
    /// go.
    pub forced: bool,
    /// The servers it asks, as their URLs.
    pub servers: Vec<String>,
}

/// Reads `losos-adblock encrypted-dns status`: the mode on the first line,
/// then the servers (`URL at [addresses]`), or why it is off.
#[must_use]
pub fn parse_status(out: &str) -> Option<Status> {
    let mut lines = out.lines();
    let mode = match lines.next()?.trim() {
        "on" => Mode::On,
        "strict" => Mode::Strict,
        "off" => Mode::Off,
        _ => return None,
    };
    let mut forced = false;
    let mut servers = Vec::new();
    for line in lines {
        if line.starts_with("forced") {
            forced = true;
        } else if let Some(url) = line.split_whitespace().next() {
            servers.push(url.to_owned());
        }
    }
    Some(Status {
        mode,
        forced,
        servers,
    })
}

/// The line under the switch.
#[must_use]
pub fn describe(status: &Status) -> String {
    let servers = if status.servers.is_empty() {
        t!("no server").to_owned()
    } else {
        status.servers.join(", ")
    };
    match (status.mode, status.forced) {
        (_, true) => {
            t!("Set aside while schizo mode, a VPN or an edge decides where names go.").into()
        }
        (Mode::On, _) => t!(
            "Names go to %{servers}, encrypted. Behind a hotel's or a train's sign-in page they go to the network's server until you are signed in.",
            servers
        ),
        (Mode::Strict, _) => t!(
            "Names go to %{servers}, encrypted, or not at all. Wi-Fi with a sign-in page may not open its page.",
            servers
        ),
        (Mode::Off, _) => t!("Names go to the network's own server, which sees every one.").into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_status() {
        let status = parse_status(
            "on\nhttps://dns.quad9.net/dns-query at [9.9.9.9:443]\ntls://dns.mullvad.net at [194.242.2.2:853]\n",
        )
        .unwrap();
        assert_eq!(
            status,
            Status {
                mode: Mode::On,
                forced: false,
                servers: vec![
                    "https://dns.quad9.net/dns-query".into(),
                    "tls://dns.mullvad.net".into()
                ],
            }
        );
        let forced = parse_status("off\nforced to /run/losos-adblock/upstreams\n").unwrap();
        assert!(forced.forced);
        assert_eq!(forced.servers.len(), 0);
        assert_eq!(parse_status("strict\n").unwrap().mode, Mode::Strict);
        assert_eq!(parse_status("usage: …"), None);
    }

    #[test]
    fn strict_shows_as_on() {
        let on = |out| parse_status(out).unwrap().mode.is_on();
        assert!(on("on\n"));
        assert!(on("strict\n"));
        assert!(!on("off\n"));
    }

    #[test]
    fn says_where_names_go() {
        let mut status = parse_status("strict\ntls://dns.example at [192.0.2.1:853]").unwrap();
        assert!(describe(&status).contains("tls://dns.example"));
        assert!(describe(&status).contains("or not at all"));
        status.forced = true;
        assert_eq!(
            describe(&status),
            "Set aside while schizo mode, a VPN or an edge decides where names go."
        );
        status = parse_status("off").unwrap();
        assert!(describe(&status).contains("sees every one"));
    }

    #[test]
    fn is_set_through_its_unit() {
        assert_eq!(
            set_argv(true),
            [
                "losos-system",
                "start",
                "losos-adblock-encrypted-dns@on.service"
            ]
        );
        assert_eq!(
            set_argv(false),
            [
                "losos-system",
                "start",
                "losos-adblock-encrypted-dns@off.service"
            ]
        );
    }
}
