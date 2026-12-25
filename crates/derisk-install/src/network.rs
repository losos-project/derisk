//! The network, as the setup screens need it: whether the machine is online,
//! what each wired port is doing, and Wi-Fi, all through NetworkManager.
//!
//! NetworkManager runs DHCP on every wired port with a cable and on the
//! Wi-Fi network it joins, so joining one is all there is to do here; a
//! cable plugged in gets the machine online with nothing asked. It is spoken
//! to through `nmcli` in terse mode (`-t`), whose fields are separated by
//! colons, with a colon or backslash inside a value escaped by a backslash:
//! nmcli is NetworkManager's own client, does the D-Bus and polkit work, and
//! keeps a passphrase out of any command line by reading it from a pipe.
//!
//! `wpa_supplicant`'s control socket and networkd's state files were spoken to
//! directly before, and went with networkd: on NetworkManager, `wpa_supplicant`
//! has no control socket and networkd does not run.

mod connection;
mod device;
mod scan;
mod security;

use std::{
    io,
    process::{Command, Stdio},
};

pub use connection::{CONNECT_SECONDS, Saved, add_args, bring_up, parse_added, parse_connections};
pub use device::{Device, Wired, WiredState, parse_devices, wifi_device, wifi_ready, wired};
pub use scan::{Network, decode_hex, parse_wifi_list};
pub use security::{Security, Settings};

/// NetworkManager's client, from the system profile.
pub const NMCLI: &str = "nmcli";

/// Runs `nmcli -t` with `args` and returns what it printed. Its own error
/// line, without the `Error: ` in front, is the error; a polkit refusal is
/// [`io::ErrorKind::PermissionDenied`].
pub fn nmcli(args: &[&str]) -> io::Result<String> {
    let out = Command::new(NMCLI)
        .arg("-t")
        .args(args)
        .stdin(Stdio::null())
        .output()?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(nmcli_error(&String::from_utf8_lossy(&out.stderr)))
    }
}

/// An error from nmcli's stderr.
#[must_use]
pub fn nmcli_error(stderr: &str) -> io::Error {
    let line = stderr
        .lines()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("nmcli failed")
        .trim();
    let line = line.strip_prefix("Error: ").unwrap_or(line);
    let lower = line.to_lowercase();
    if lower.contains("not authorized") || lower.contains("insufficient privileges") {
        io::Error::new(io::ErrorKind::PermissionDenied, line.to_owned())
    } else {
        io::Error::other(line.to_owned())
    }
}

/// One line of terse output, split at the colons that are not escaped, with
/// the escapes undone.
#[must_use]
pub fn fields(line: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                if let Some(next) = chars.next() {
                    out.last_mut().expect("never empty").push(next);
                }
            }
            ':' => out.push(String::new()),
            c => out.last_mut().expect("never empty").push(c),
        }
    }
    out
}

/// Whether `nmcli -t -f STATE general` says the machine reaches beyond its
/// own networks: `connected`, and not `connected (site only)` or
/// `(local only)`.
pub fn parse_online(general: &str) -> bool {
    general.lines().next().map(str::trim) == Some("connected")
}
