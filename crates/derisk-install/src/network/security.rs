//! How a network asks to be joined, and what NetworkManager is told for it.

use derisk_words::t;
use std::io;

/// `nmcli connection add`'s property-value pairs.
pub type Settings = Vec<(&'static str, String)>;

/// How a network asks to be joined.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Security {
    /// No encryption.
    Open,
    /// Opportunistic Wireless Encryption: encrypted, and no passphrase.
    Owe,
    /// WPA2-Personal, WPA3-Personal, or a transition network offering both.
    Passphrase {
        /// WPA2-Personal (or the first WPA).
        psk: bool,
        /// WPA3-Personal.
        sae: bool,
    },
    /// 802.1X and WEP. The first needs more than a passphrase to describe,
    /// and the second is not worth describing; `nmcli` on another terminal
    /// can still join either.
    Unsupported(&'static str),
}

impl Security {
    /// Reads `nmcli device wifi list`'s SECURITY, such as `WPA2`, `WPA1
    /// WPA2`, `WPA2 WPA3`, `WPA3 802.1X`, `OWE` or nothing for an open
    /// network.
    #[must_use]
    pub fn from_nm(security: &str) -> Self {
        let words: Vec<&str> = security.split_whitespace().collect();
        let has = |word: &str| words.contains(&word);
        if has("802.1X") {
            Security::Unsupported("802.1X")
        } else if has("WEP") {
            Security::Unsupported("WEP")
        } else if has("WPA1") || has("WPA2") || has("WPA3") {
            Security::Passphrase {
                psk: has("WPA1") || has("WPA2"),
                sae: has("WPA3"),
            }
        } else if words.iter().any(|w| w.starts_with("OWE")) {
            Security::Owe
        } else {
            Security::Open
        }
    }

    /// Whether joining asks for a passphrase.
    #[must_use]
    pub fn needs_passphrase(self) -> bool {
        matches!(self, Security::Passphrase { .. })
    }

    /// A short name, such as `WPA2`.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Security::Open => "open",
            Security::Owe => "OWE",
            Security::Passphrase {
                psk: true,
                sae: true,
            } => "WPA2/WPA3",
            Security::Passphrase { sae: true, .. } => "WPA3",
            Security::Passphrase { .. } => "WPA2",
            Security::Unsupported(what) => what,
        }
    }

    /// The `nmcli connection add` settings for this network beside its SSID, and the
    /// secret to hand over when it is brought up, as a line of nmcli's `passwd-file`.
    ///
    /// # Errors
    /// When `passphrase` cannot be one for this network, or it cannot be joined at all.
    pub fn settings(self, passphrase: &str) -> io::Result<(Settings, Option<String>)> {
        match self {
            Security::Open => Ok((Vec::new(), None)),
            // OWE requires management frame protection by definition.
            Security::Owe => Ok((
                vec![
                    ("wifi-sec.key-mgmt", "owe".into()),
                    ("wifi-sec.pmf", "required".into()),
                ],
                None,
            )),
            Security::Passphrase { psk, .. } => {
                if passphrase.chars().any(char::is_control) {
                    return Err(io::Error::other(t!(
                        "The passphrase cannot hold control characters."
                    )));
                }
                if psk {
                    // WPA2's passphrase is 8 to 63 printable ASCII characters,
                    // or 64 hex digits that are the raw key.
                    let raw =
                        passphrase.len() == 64 && passphrase.bytes().all(|b| b.is_ascii_hexdigit());
                    let ascii = passphrase.bytes().all(|b| (0x20..0x7f).contains(&b));
                    let quoted = ascii && (8..=63).contains(&passphrase.len());
                    if !(raw || quoted) {
                        return Err(io::Error::other(t!(
                            "A WPA2 passphrase is 8 to 63 ASCII characters long."
                        )));
                    }
                } else if passphrase.is_empty() {
                    return Err(io::Error::other(t!("The passphrase is empty.")));
                }
                // A transition network is joined as WPA2, which every card
                // can do; WPA3 alone requires protected management frames.
                let settings = if psk {
                    vec![("wifi-sec.key-mgmt", "wpa-psk".into())]
                } else {
                    vec![
                        ("wifi-sec.key-mgmt", "sae".into()),
                        ("wifi-sec.pmf", "required".into()),
                    ]
                };
                // NetworkManager keeps WPA3's passphrase in `psk` too.
                Ok((
                    settings,
                    Some(format!("802-11-wireless-security.psk:{passphrase}")),
                ))
            }
            Security::Unsupported(what) => Err(io::Error::other(t!(
                "%{what} networks cannot be joined from here; use nmcli in a terminal.",
                what
            ))),
        }
    }
}
