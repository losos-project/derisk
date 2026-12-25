//! Wi-Fi networks in range and how each is secured.

use derisk_install::network::{self, Security};

#[test]
fn wifi_list_keeps_the_strongest_of_each_ssid() {
    // IN-USE, SSID-HEX, SIGNAL, SECURITY: "home" twice, "cafe" open, a
    // hidden network with no SSID, "my net" offering WPA2 and WPA3, and a
    // line that is not one.
    let text = " :686F6D65:40:WPA2\n\
        *:686F6D65:82:WPA2\n\
         :63616665:60:\n\
         ::90:WPA2\n\
         :6D79206E6574:70:WPA2 WPA3\n\
        garbage\n";
    let (networks, in_use) = network::parse_wifi_list(text);
    let names: Vec<_> = networks.iter().map(|n| (n.name(), n.signal)).collect();
    assert_eq!(
        names,
        [
            ("home".to_string(), 82),
            ("my net".to_string(), 70),
            ("cafe".to_string(), 60)
        ]
    );
    assert_eq!(in_use.as_deref(), Some(&b"home"[..]));
    assert_eq!(
        networks[1].security,
        Security::Passphrase {
            psk: true,
            sae: true
        }
    );
    assert_eq!(networks[2].security, Security::Open);
}

#[test]
fn ssids_are_read_as_hex() {
    assert_eq!(network::decode_hex("41FF00"), Some(vec![0x41, 0xff, 0]));
    assert_eq!(network::decode_hex("--"), None);
}

#[test]
fn security_from_networkmanager() {
    assert_eq!(
        Security::from_nm("WPA2 802.1X"),
        Security::Unsupported("802.1X")
    );
    assert_eq!(Security::from_nm("WEP"), Security::Unsupported("WEP"));
    assert_eq!(
        Security::from_nm("WPA3"),
        Security::Passphrase {
            psk: false,
            sae: true
        }
    );
    assert_eq!(
        Security::from_nm("WPA1 WPA2"),
        Security::Passphrase {
            psk: true,
            sae: false
        }
    );
    assert_eq!(Security::from_nm("OWE"), Security::Owe);
    assert_eq!(Security::from_nm("OWE-TM"), Security::Owe);
    assert_eq!(Security::from_nm(""), Security::Open);
}

#[test]
fn passphrase_settings() {
    let wpa2 = Security::Passphrase {
        psk: true,
        sae: false,
    };
    let (settings, secret) = wpa2.settings("correct horse").unwrap();
    assert_eq!(settings, [("wifi-sec.key-mgmt", "wpa-psk".to_string())]);
    assert_eq!(
        secret.as_deref(),
        Some("802-11-wireless-security.psk:correct horse")
    );
    assert!(wpa2.settings(&"0123456789abcdef".repeat(4)).is_ok());
    assert!(wpa2.settings("short").is_err());
    assert!(wpa2.settings(&"x".repeat(64)).is_err());
    assert!(wpa2.settings("pässword").is_err());

    let wpa3 = Security::Passphrase {
        psk: false,
        sae: true,
    };
    let (settings, secret) = wpa3.settings("pässwörd \"quoted\"").unwrap();
    assert_eq!(
        settings,
        [
            ("wifi-sec.key-mgmt", "sae".to_string()),
            ("wifi-sec.pmf", "required".to_string())
        ]
    );
    assert_eq!(
        secret.as_deref(),
        Some("802-11-wireless-security.psk:pässwörd \"quoted\"")
    );
    assert!(wpa3.settings("").is_err());
    // A line break would end nmcli's passwd-file line.
    assert!(wpa3.settings("line\nbreak").is_err());

    let transition = Security::Passphrase {
        psk: true,
        sae: true,
    };
    let (settings, _) = transition.settings("12345678").unwrap();
    assert_eq!(settings, [("wifi-sec.key-mgmt", "wpa-psk".to_string())]);

    assert_eq!(Security::Open.settings("").unwrap(), (Vec::new(), None));
    assert!(Security::Owe.settings("").unwrap().1.is_none());
    assert!(
        Security::Unsupported("802.1X")
            .settings("anything")
            .is_err()
    );
}
