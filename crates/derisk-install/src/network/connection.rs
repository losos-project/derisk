//! Wi-Fi connections NetworkManager keeps: listing, adding and bringing
//! them up.

use std::{
    io::{self, Write},
    process::{Child, Command, Stdio},
};

use super::{NMCLI, Network, Settings, fields};

/// A saved Wi-Fi connection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Saved {
    /// NetworkManager's UUID for it.
    pub id: String,
    /// The SSID's bytes, as nmcli prints it.
    pub ssid: Vec<u8>,
    /// Whether it is the connection in use.
    pub current: bool,
}

impl Saved {
    /// The SSID as text.
    #[must_use]
    pub fn name(&self) -> String {
        String::from_utf8_lossy(&self.ssid).into_owned()
    }
}

/// `nmcli -t -f UUID,TYPE,ACTIVE connection show`: the UUIDs of the Wi-Fi
/// connections, and whether each is active.
#[must_use]
pub fn parse_connections(text: &str) -> Vec<(String, bool)> {
    text.lines()
        .filter_map(|line| {
            let [uuid, kind, active]: [String; 3] = fields(line).try_into().ok()?;
            (kind == "802-11-wireless").then_some((uuid, active == "yes"))
        })
        .collect()
}

/// The UUID in `nmcli connection add`'s "Connection 'name' (uuid)
/// successfully added."
#[must_use]
pub fn parse_added(text: &str) -> Option<String> {
    let start = text.rfind('(')? + 1;
    let end = start + text[start..].find(')')?;
    Some(text[start..end].to_owned())
}

/// The arguments of `nmcli connection add` for `network` on `interface`. A
/// connection added with `save` false lives only until NetworkManager
/// restarts, as on the live installer, which has nowhere to keep it.
#[must_use]
pub fn add_args(
    network: &Network,
    interface: &str,
    settings: &Settings,
    save: bool,
) -> Vec<String> {
    let name = network.name();
    let mut args: Vec<String> = [
        "connection",
        "add",
        "type",
        "wifi",
        "ifname",
        interface,
        "con-name",
        &name,
        "ssid",
        &name,
        "save",
        if save { "yes" } else { "no" },
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    for (key, value) in settings {
        args.push((*key).to_owned());
        args.push(value.clone());
    }
    args
}

/// How long `nmcli connection up` waits for association, the handshake and
/// DHCP. A wrong passphrase looks like a handshake that never completes, so
/// this is also how long it takes to say so.
pub const CONNECT_SECONDS: u32 = 30;

/// Brings up the connection `uuid` in the background, handing `secret` (a `passwd-file`
/// line) through a pipe. The child's exit says whether the join worked.
///
/// # Errors
/// When nmcli cannot be started or does not take the secret.
pub fn bring_up(uuid: &str, secret: Option<&str>) -> io::Result<Child> {
    let wait = CONNECT_SECONDS.to_string();
    let mut command = Command::new(NMCLI);
    command.args(["--wait", &wait, "connection", "up", "uuid", uuid]);
    if secret.is_some() {
        command.args(["passwd-file", "/dev/stdin"]);
    }
    let mut child = command
        .stdin(if secret.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()?;
    if let (Some(secret), Some(mut stdin)) = (secret, child.stdin.take()) {
        stdin.write_all(secret.as_bytes())?;
        stdin.write_all(b"\n")?;
    }
    Ok(child)
}
