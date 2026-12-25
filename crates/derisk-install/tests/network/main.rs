//! The network pieces the setup screens use, against nmcli's terse output.

mod wifi;

use derisk_install::network::{self, Device, Network, Security, WiredState};

#[test]
fn terse_fields_split_at_unescaped_colons() {
    assert_eq!(network::fields("a:b\\:c:d\\\\e"), ["a", "b:c", "d\\e"]);
    assert_eq!(network::fields("::"), ["", "", ""]);
    assert_eq!(network::fields(""), [""]);
}

#[test]
fn online_state() {
    assert!(network::parse_online("connected\n"));
    assert!(!network::parse_online("connected (site only)\n"));
    assert!(!network::parse_online("connecting\n"));
    assert!(!network::parse_online("disconnected\n"));
    assert!(!network::parse_online(""));
}

#[test]
fn wired_ports_and_their_state() {
    let devices = network::parse_devices(
        "wlan0:wifi:disconnected\n\
         eth1:ethernet:unavailable\n\
         eth0:ethernet:connected\n\
         enp3s0:ethernet:connecting (getting IP configuration)\n\
         virbr0:bridge:unmanaged\n\
         vnet0:ethernet:unmanaged\n\
         adblock0:dummy:connected\n\
         lo:loopback:connected (externally)\n",
    );
    let ports: Vec<_> = network::wired(&devices)
        .into_iter()
        .map(|w| (w.name, w.state))
        .collect();
    assert_eq!(
        ports,
        [
            ("enp3s0".to_string(), WiredState::Configuring),
            ("eth0".to_string(), WiredState::Online),
            ("eth1".to_string(), WiredState::NoCable),
        ]
    );
    assert_eq!(
        network::wifi_device(&devices),
        Some(&Device {
            name: "wlan0".into(),
            kind: "wifi".into(),
            state: "disconnected".into()
        })
    );
    assert!(network::wifi_ready("disconnected"));
    assert!(!network::wifi_ready("unavailable"));
}

#[test]
fn saved_connections_and_new_ones() {
    let saved = network::parse_connections(
        "0b1c2d3e-0000-4000-8000-000000000001:802-11-wireless:yes\n\
         0b1c2d3e-0000-4000-8000-000000000002:802-3-ethernet:yes\n\
         0b1c2d3e-0000-4000-8000-000000000003:802-11-wireless:no\n",
    );
    assert_eq!(
        saved,
        [
            ("0b1c2d3e-0000-4000-8000-000000000001".to_string(), true),
            ("0b1c2d3e-0000-4000-8000-000000000003".to_string(), false)
        ]
    );
    assert_eq!(
        network::parse_added(
            "Connection 'my (home) net' (0b1c2d3e-0000-4000-8000-000000000004) successfully added.\n"
        )
        .as_deref(),
        Some("0b1c2d3e-0000-4000-8000-000000000004")
    );

    let net = Network {
        ssid: b"home".to_vec(),
        signal: 80,
        security: Security::Passphrase {
            psk: true,
            sae: false,
        },
    };
    let (settings, _) = net.security.settings("correct horse").unwrap();
    let args = network::add_args(&net, "wlan0", &settings, false);
    assert_eq!(
        args,
        [
            "connection",
            "add",
            "type",
            "wifi",
            "ifname",
            "wlan0",
            "con-name",
            "home",
            "ssid",
            "home",
            "save",
            "no",
            "wifi-sec.key-mgmt",
            "wpa-psk"
        ]
    );
    // The passphrase is never on the command line.
    assert!(!args.iter().any(|a| a.contains("correct horse")));
}

#[test]
fn polkit_refusals_are_permission_errors() {
    let error = network::nmcli_error(
        "Error: Connection activation failed: Not authorized to control networking.\n",
    );
    assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
    let error = network::nmcli_error(
        "Error: Connection activation failed: Secrets were required, but not provided.\n",
    );
    assert_eq!(error.kind(), std::io::ErrorKind::Other);
    assert_eq!(
        error.to_string(),
        "Connection activation failed: Secrets were required, but not provided."
    );
}
