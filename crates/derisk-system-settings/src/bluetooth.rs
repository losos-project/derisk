//! The Bluetooth page: the adapter, the devices paired with it, and the
//! ones nearby.
//!
//! BlueZ owns all of it, so the page applies at once, like the Sign-in
//! page, and asks through `bluetoothctl`, whose one-shot commands answer
//! on stdout and exit non-zero when BlueZ refuses. Every command runs on a
//! worker thread with `--timeout`, because bluetoothctl waits for
//! bluetoothd forever when the daemon is not running.
//!
//! Pairing registers bluetoothctl's agent as `NoInputNoOutput`: there is no
//! terminal for it to show a passkey on or read one from, so headphones,
//! speakers, mice and controllers, which pair with "just works", pair
//! here, and a keyboard that asks for a typed passkey does not yet.

pub mod state;

use derisk_words::t;

/// How long a command may wait for bluetoothd, in seconds.
pub(crate) const WAIT: &str = "5";
/// How long a scan looks for devices, in seconds.
const SCAN: &str = "10";
/// How long pairing may take, in seconds: the device may need its own
/// button pressed.
const PAIR: &str = "30";

/// The adapter, as `bluetoothctl show` describes it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Adapter {
    /// Its name.
    pub name: String,
    /// Whether its radio is on.
    pub powered: bool,
}

/// Reads `bluetoothctl show`: `None` without an adapter.
#[must_use]
pub fn parse_show(output: &str) -> Option<Adapter> {
    if !output.lines().any(|l| l.starts_with("Controller ")) {
        return None;
    }
    let field = |key: &str| {
        output.lines().find_map(|l| {
            l.trim()
                .strip_prefix(key)
                .and_then(|rest| rest.strip_prefix(':'))
                .map(|v| v.trim().to_owned())
        })
    };
    Some(Adapter {
        name: field("Alias").or_else(|| field("Name")).unwrap_or_default(),
        powered: field("Powered").as_deref() == Some("yes"),
    })
}

/// A device BlueZ knows.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Device {
    /// Its address, `AA:BB:CC:DD:EE:FF`.
    pub address: String,
    /// What it calls itself.
    pub name: String,
    /// Whether it is paired with this machine.
    pub paired: bool,
    /// Whether it is connected now.
    pub connected: bool,
}

impl Device {
    /// Whether the device never said its name, so BlueZ named it after its
    /// address. A scan finds many of these, and a list of them helps nobody
    /// pick one.
    #[must_use]
    pub fn unnamed(&self) -> bool {
        self.name
            .replace('-', ":")
            .eq_ignore_ascii_case(&self.address)
    }
}

/// Reads `bluetoothctl devices`: one `Device <address> <name>` per line,
/// in BlueZ's order.
pub fn parse_devices(output: &str) -> impl Iterator<Item = (String, String)> + '_ {
    output.lines().filter_map(|line| {
        let rest = line.strip_prefix("Device ")?;
        let (address, name) = rest.split_once(' ').unwrap_or((rest, ""));
        (address.len() == 17).then(|| (address.to_owned(), name.trim().to_owned()))
    })
}

/// Every device from the three `devices` listings, paired ones first.
#[must_use]
pub fn merge(all: &str, paired: &str, connected: &str) -> Vec<Device> {
    let paired: Vec<String> = parse_devices(paired).map(|(a, _)| a).collect();
    let connected: Vec<String> = parse_devices(connected).map(|(a, _)| a).collect();
    let mut devices: Vec<Device> = parse_devices(all)
        .map(|(address, name)| Device {
            paired: paired.contains(&address),
            connected: connected.contains(&address),
            address,
            name,
        })
        .collect();
    devices.sort_by_key(|d| !d.paired);
    devices
}

/// A change, as the bluetoothctl commands that make it, run in order until
/// one fails.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Job {
    /// What the page says while it runs.
    pub label: String,
    /// The command lines.
    pub steps: Vec<Vec<String>>,
}

pub(crate) fn bluetoothctl(timeout: &str, args: &[&str]) -> Vec<String> {
    ["bluetoothctl", "--timeout", timeout]
        .into_iter()
        .chain(args.iter().copied())
        .map(str::to_owned)
        .collect()
}

/// Turns the adapter's radio on or off.
#[must_use]
pub fn power(on: bool) -> Job {
    Job {
        label: if on {
            t!("Turning Bluetooth on")
        } else {
            t!("Turning Bluetooth off")
        }
        .into(),
        steps: vec![bluetoothctl(
            WAIT,
            &["power", if on { "on" } else { "off" }],
        )],
    }
}

/// Looks for devices nearby.
#[must_use]
pub fn scan() -> Job {
    Job {
        label: t!("Looking for devices").into(),
        steps: vec![bluetoothctl(SCAN, &["scan", "on"])],
    }
}

/// Pairs with `device`, trusts it so it may reconnect by itself, and
/// connects to it.
#[must_use]
pub fn pair(device: &Device) -> Job {
    let a = device.address.as_str();
    Job {
        label: t!("Pairing with %{name}", name = device.name),
        steps: vec![
            bluetoothctl(PAIR, &["--agent", "NoInputNoOutput", "pair", a]),
            bluetoothctl(WAIT, &["trust", a]),
            bluetoothctl(PAIR, &["connect", a]),
        ],
    }
}

/// Connects to a paired device.
#[must_use]
pub fn connect(device: &Device) -> Job {
    Job {
        label: t!("Connecting to %{name}", name = device.name),
        steps: vec![bluetoothctl(PAIR, &["connect", &device.address])],
    }
}

/// Disconnects a device.
#[must_use]
pub fn disconnect(device: &Device) -> Job {
    Job {
        label: t!("Disconnecting %{name}", name = device.name),
        steps: vec![bluetoothctl(WAIT, &["disconnect", &device.address])],
    }
}

/// Unpairs a device, which BlueZ then forgets.
#[must_use]
pub fn forget(device: &Device) -> Job {
    Job {
        label: t!("Forgetting %{name}", name = device.name),
        steps: vec![bluetoothctl(WAIT, &["remove", &device.address])],
    }
}
