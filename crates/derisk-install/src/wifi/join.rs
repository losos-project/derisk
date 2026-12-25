//! Joining a network: starting it, and tidying up the connections after.

use std::process::Child;

use crate::network::{self, Network, Saved};

pub(super) struct Joining {
    pub(super) name: String,
    ssid: Vec<u8>,
    pub(super) uuid: String,
    /// Whether the connection was saved before this join, so a failed join
    /// leaves it saved instead of removing it.
    pub(super) existing: bool,
    /// `nmcli connection up`, which ends when the join worked or failed.
    pub(super) child: Child,
}

/// Starts joining `network`: a saved connection is brought up as it is when
/// no passphrase is given, and otherwise a new one is added for it and
/// brought up with `passphrase`.
pub(super) fn start_join(
    network: &Network,
    passphrase: &str,
    interface: &str,
    saved: &[Saved],
    save: bool,
) -> std::io::Result<Joining> {
    let known = saved
        .iter()
        .find(|s| s.ssid == network.ssid)
        .filter(|_| passphrase.is_empty());
    let (uuid, existing, secret) = match known {
        Some(known) => (known.id.clone(), true, None),
        None => {
            let (settings, secret) = network.security.settings(passphrase)?;
            let args = network::add_args(network, interface, &settings, save);
            let args: Vec<&str> = args.iter().map(String::as_str).collect();
            let added = network::nmcli(&args)?;
            let uuid = network::parse_added(&added)
                .ok_or_else(|| std::io::Error::other(format!("nmcli said {}", added.trim())))?;
            (uuid, false, secret)
        }
    };
    match network::bring_up(&uuid, secret.as_deref()) {
        Ok(child) => Ok(Joining {
            name: network.name(),
            ssid: network.ssid.clone(),
            uuid,
            existing,
            child,
        }),
        Err(e) => {
            if !existing {
                let _ = network::nmcli(&["connection", "delete", "uuid", &uuid]);
            }
            Err(e)
        }
    }
}

/// A join replaced by another before it finished: stopped, and its new
/// connection removed.
pub(super) fn abandon(mut old: Joining) {
    let _ = old.child.kill();
    let _ = old.child.wait();
    if !old.existing {
        let _ = network::nmcli(&["connection", "delete", "uuid", &old.uuid]);
    }
}

/// A join went through: an older connection for the same network gives way
/// to the one whose passphrase just worked.
pub(super) fn finish(joined: &Joining, saved: &[Saved]) {
    for stale in saved
        .iter()
        .filter(|s| s.id != joined.uuid && s.ssid == joined.ssid)
    {
        let _ = network::nmcli(&["connection", "delete", "uuid", &stale.id]);
    }
}
