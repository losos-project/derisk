//! The thread that talks to NetworkManager: it carries out orders and
//! publishes what it sees.

use std::{
    collections::HashMap,
    io::Read,
    sync::{
        Mutex,
        mpsc::{Receiver, RecvTimeoutError},
    },
    time::{Duration, Instant},
};

use super::{
    Order, Status,
    join::{Joining, abandon, finish, start_join},
};
use crate::network::{self, Saved};

/// How long a scan is given before its results are final.
const SCAN_TIME: Duration = Duration::from_secs(4);
/// How often the worker looks again. Every look runs nmcli a few times, so
/// it is less often than a frame and often enough to follow a join.
const POLL: Duration = Duration::from_secs(1);

/// The sentence for a failed nmcli call. NetworkManager's polkit rule lets
/// the networkmanager group change networks; setup runs as root.
fn say(error: &std::io::Error) -> String {
    if error.kind() == std::io::ErrorKind::PermissionDenied {
        "This account may not change Wi-Fi networks. It needs to be in the \
         networkmanager group."
            .into()
    } else {
        error.to_string()
    }
}

pub(super) fn worker(shared: &Mutex<Status>, orders: &Receiver<Order>, save: bool) {
    let mut scan_since: Option<Instant> = None;
    let mut joining: Option<Joining> = None;
    // SSIDs of saved connections by UUID: reading one is a call of its own,
    // and a connection's SSID does not change.
    let mut ssids: HashMap<String, Vec<u8>> = HashMap::new();
    let mut scanned_first = false;
    loop {
        let order = match orders.recv_timeout(POLL) {
            Ok(order) => Some(order),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        let mut status = shared.lock().map(|s| s.clone()).unwrap_or_default();
        status.online = network::nmcli(&["-f", "STATE", "general"])
            .is_ok_and(|general| network::parse_online(&general));
        let devices = network::nmcli(&["-f", "DEVICE,TYPE,STATE", "device"])
            .map(|text| network::parse_devices(&text))
            .unwrap_or_default();
        status.wired = network::wired(&devices);
        let wifi = network::wifi_device(&devices).cloned();
        status.interface = wifi.as_ref().map(|d| d.name.clone());
        status.wifi_ready = wifi.as_ref().is_some_and(|d| network::wifi_ready(&d.state));

        // Joins and forgets change the saved connections; they are read
        // again after one.
        let mut changed = order.is_some();
        let known = saved(&mut ssids);
        if let Some(device) = wifi.as_ref().filter(|_| status.wifi_ready) {
            let interface = device.name.as_str();
            if !scanned_first {
                scanned_first = true;
                rescan(interface);
                scan_since = Some(Instant::now());
            }
            match order {
                // A refusal to scan again so soon after the last scan
                // leaves that scan's results, which serve as well.
                Some(Order::Scan) => {
                    rescan(interface);
                    scan_since = Some(Instant::now());
                }
                Some(Order::Join(network, passphrase)) => {
                    if let Some(old) = joining.take() {
                        abandon(old);
                    }
                    match start_join(&network, &passphrase, interface, &known, save) {
                        Ok(j) => {
                            status.message = None;
                            joining = Some(j);
                        }
                        Err(e) => status.message = Some(say(&e)),
                    }
                }
                Some(Order::Forget(id)) => {
                    if let Err(e) = network::nmcli(&["connection", "delete", "uuid", &id]) {
                        status.message = Some(say(&e));
                    }
                }
                None => {}
            }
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
                status.networks = networks;
                status.connected = in_use.map(|ssid| String::from_utf8_lossy(&ssid).into_owned());
            }
            if scan_since.is_some_and(|t| t.elapsed() > SCAN_TIME) {
                scan_since = None;
            }
        } else {
            status.networks.clear();
            status.connected = None;
        }

        if let Some(j) = joining.as_mut()
            && let Ok(Some(exit)) = j.child.try_wait()
        {
            let j = joining.take().expect("just matched");
            changed = true;
            if exit.success() {
                finish(&j, &known);
            } else {
                let mut reason = String::new();
                if let Some(mut err) = j.child.stderr {
                    let _ = err.read_to_string(&mut reason);
                }
                if !j.existing {
                    let _ = network::nmcli(&["connection", "delete", "uuid", &j.uuid]);
                }
                let reason = network::nmcli_error(&reason);
                status.message = Some(if reason.kind() == std::io::ErrorKind::PermissionDenied {
                    say(&reason)
                } else {
                    format!(
                        "Could not join {}. Check the passphrase and try again.",
                        j.name
                    )
                });
            }
        }
        status.saved = if changed { saved(&mut ssids) } else { known };
        status.scanning = scan_since.is_some();
        status.joining = joining.as_ref().map(|j| j.name.clone());
        if let Ok(mut s) = shared.lock() {
            *s = status;
        }
    }
}

/// Asks the Wi-Fi interface to scan; a refusal (a scan just ran) is fine.
fn rescan(interface: &str) {
    let _ = network::nmcli(&["device", "wifi", "rescan", "ifname", interface]);
}

/// The saved Wi-Fi connections, with each one's SSID from `ssids` or read
/// once into it.
fn saved(ssids: &mut HashMap<String, Vec<u8>>) -> Vec<Saved> {
    let connections = network::nmcli(&["-f", "UUID,TYPE,ACTIVE", "connection", "show"])
        .map(|text| network::parse_connections(&text))
        .unwrap_or_default();
    ssids.retain(|uuid, _| connections.iter().any(|(u, _)| u == uuid));
    connections
        .into_iter()
        .filter_map(|(id, current)| {
            if !ssids.contains_key(&id) {
                let ssid = network::nmcli(&[
                    "-g",
                    "802-11-wireless.ssid",
                    "connection",
                    "show",
                    "uuid",
                    &id,
                ])
                .ok()?;
                ssids.insert(id.clone(), ssid.trim_end_matches('\n').as_bytes().to_vec());
            }
            Some(Saved {
                ssid: ssids[&id].clone(),
                id,
                current,
            })
        })
        .collect()
}
