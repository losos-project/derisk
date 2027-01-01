//! The network devices, and what the wired and Wi-Fi ones are doing.

use super::fields;
use derisk_words::t;

/// A network device, from `nmcli -t -f DEVICE,TYPE,STATE device`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Device {
    /// The interface name.
    pub name: String,
    /// NetworkManager's type for it, such as `ethernet` or `wifi`.
    pub kind: String,
    /// Its state, such as `connected`, `unavailable` or `connecting
    /// (getting IP configuration)`.
    pub state: String,
}

/// `nmcli -t -f DEVICE,TYPE,STATE device`, one device a line.
#[must_use]
pub fn parse_devices(text: &str) -> Vec<Device> {
    text.lines()
        .filter_map(|line| {
            let [name, kind, state]: [String; 3] = fields(line).try_into().ok()?;
            Some(Device { name, kind, state })
        })
        .collect()
}

/// What a wired port is doing, in the order someone plugging in a cable
/// sees it happen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WiredState {
    /// Nothing on the other end.
    NoCable,
    /// A cable, and no address yet.
    Configuring,
    /// An address and a route.
    Online,
}

impl WiredState {
    /// How the setup screens say it.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            WiredState::NoCable => t!("no cable"),
            WiredState::Configuring => t!("cable in, getting an address"),
            WiredState::Online => "online",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// A wired port.
pub struct Wired {
    /// The interface name.
    pub name: String,
    /// What it is doing.
    pub state: WiredState,
}

/// The wired ports among `devices`: NetworkManager's `ethernet` ones that it
/// manages, which leaves out loopback, bridges, veths and the machines'
/// ports, which it is told to leave alone. `unavailable` is NetworkManager's
/// word for a port with no carrier.
#[must_use]
pub fn wired(devices: &[Device]) -> Vec<Wired> {
    let mut ports: Vec<Wired> = devices
        .iter()
        .filter(|d| d.kind == "ethernet" && d.state != "unmanaged")
        .map(|d| Wired {
            name: d.name.clone(),
            state: if d.state == "unavailable" {
                WiredState::NoCable
            } else if d.state.starts_with("connected") {
                WiredState::Online
            } else {
                WiredState::Configuring
            },
        })
        .collect();
    ports.sort_by(|a, b| a.name.cmp(&b.name));
    ports
}

/// The first Wi-Fi device among `devices`, by name.
#[must_use]
pub fn wifi_device(devices: &[Device]) -> Option<&Device> {
    devices
        .iter()
        .filter(|d| d.kind == "wifi")
        .min_by(|a, b| a.name.cmp(&b.name))
}

/// Whether a Wi-Fi device in `state` can scan and join: not while its radio
/// is off or `wpa_supplicant` is not up yet (`unavailable`), nor when
/// NetworkManager does not manage it.
#[must_use]
pub fn wifi_ready(state: &str) -> bool {
    !matches!(state, "unavailable" | "unmanaged")
}
