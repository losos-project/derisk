//! What NetworkManager says of the network, read into a [`Status`].

use std::collections::HashMap;

use super::Status;
use crate::network::{self, Device, Saved};

impl Status {
    /// Reads whether the machine is online and what its ports do. Returns the
    /// Wi-Fi interface, if there is one.
    pub(super) fn read_devices(&mut self) -> Option<Device> {
        self.online = network::nmcli(&["-f", "STATE", "general"])
            .is_ok_and(|general| network::parse_online(&general));
        let devices = network::nmcli(&["-f", "DEVICE,TYPE,STATE", "device"])
            .map(|text| network::parse_devices(&text))
            .unwrap_or_default();
        self.wired = network::wired(&devices);
        let wifi = network::wifi_device(&devices).cloned();
        self.interface = wifi.as_ref().map(|d| d.name.clone());
        self.wifi_ready = wifi.as_ref().is_some_and(|d| network::wifi_ready(&d.state));
        wifi
    }

    /// Reads the networks `interface` last saw, and which it is joined to.
    pub(super) fn read_networks(&mut self, interface: &str) {
        if let Ok(list) = network::nmcli(&[
            "-f",
            "IN-USE,SSID-HEX,SIGNAL,SECURITY",
            "device",
            "wifi",
            "list",
            "ifname",
            interface,
            "--rescan",
            "no",
        ]) {
            let (networks, in_use) = network::parse_wifi_list(&list);
            self.networks = networks;
            self.connected = in_use.map(|ssid| String::from_utf8_lossy(&ssid).into_owned());
        }
    }
}

/// SSIDs of saved connections by UUID: reading one is a call of its own, and
/// a connection's SSID does not change.
#[derive(Default)]
pub(super) struct Ssids(HashMap<String, Vec<u8>>);

impl Ssids {
    /// The saved Wi-Fi connections, with each one's SSID, read once.
    pub(super) fn saved(&mut self) -> Vec<Saved> {
        let connections = network::nmcli(&["-f", "UUID,TYPE,ACTIVE", "connection", "show"])
            .map(|text| network::parse_connections(&text))
            .unwrap_or_default();
        self.0
            .retain(|uuid, _| connections.iter().any(|(u, _)| u == uuid));
        connections
            .into_iter()
            .filter_map(|(id, current)| {
                let ssid = self.ssid(&id)?;
                Some(Saved { id, ssid, current })
            })
            .collect()
    }

    /// The SSID of the connection `id`.
    fn ssid(&mut self, id: &str) -> Option<Vec<u8>> {
        if let Some(ssid) = self.0.get(id) {
            return Some(ssid.clone());
        }
        let ssid = network::nmcli(&[
            "-g",
            "802-11-wireless.ssid",
            "connection",
            "show",
            "uuid",
            id,
        ])
        .ok()?;
        let ssid = ssid.trim_end_matches('\n').as_bytes().to_vec();
        self.0.insert(id.to_owned(), ssid.clone());
        Some(ssid)
    }
}
