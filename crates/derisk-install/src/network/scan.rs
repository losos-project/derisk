//! The Wi-Fi networks in range.

use super::{Security, fields};

#[derive(Debug, Clone, PartialEq, Eq)]
/// A network seen in a scan.
pub struct Network {
    /// The SSID's raw bytes.
    pub ssid: Vec<u8>,
    /// From 0 to 100, as NetworkManager reports it: the strongest of every
    /// access point broadcasting the SSID.
    pub signal: u8,
    /// How it asks to be joined.
    pub security: Security,
}

impl Network {
    /// The SSID as text.
    #[must_use]
    pub fn name(&self) -> String {
        String::from_utf8_lossy(&self.ssid).into_owned()
    }
}

/// `nmcli -t -f IN-USE,SSID-HEX,SIGNAL,SECURITY device wifi list`, one access
/// point a line: one network per SSID, strongest first, and the SSID of the
/// one in use, if any. Hidden networks, which broadcast no SSID, are left
/// out.
#[must_use]
pub fn parse_wifi_list(text: &str) -> (Vec<Network>, Option<Vec<u8>>) {
    let mut networks: Vec<Network> = Vec::new();
    let mut in_use = None;
    for line in text.lines() {
        let Ok([used, ssid, signal, security]) = <[String; 4]>::try_from(fields(line)) else {
            continue;
        };
        let (Some(ssid), Ok(signal)) = (decode_hex(&ssid), signal.parse::<u8>()) else {
            continue;
        };
        if ssid.iter().all(|&b| b == 0) {
            continue;
        }
        if used.trim() == "*" {
            in_use = Some(ssid.clone());
        }
        let network = Network {
            ssid,
            signal,
            security: Security::from_nm(&security),
        };
        match networks
            .iter_mut()
            .find(|n| n.ssid == network.ssid && n.security == network.security)
        {
            Some(known) if known.signal < network.signal => *known = network,
            Some(_) => {}
            None => networks.push(network),
        }
    }
    networks.sort_by(|a, b| b.signal.cmp(&a.signal).then_with(|| a.ssid.cmp(&b.ssid)));
    (networks, in_use)
}

/// SSID-HEX's bytes; nothing for an empty or malformed one.
#[must_use]
pub fn decode_hex(text: &str) -> Option<Vec<u8>> {
    let text = text.trim();
    if text.is_empty() || !text.len().is_multiple_of(2) {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(text.get(i..i + 2)?, 16).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_ssid() {
        assert_eq!(decode_hex("6120226222"), Some(b"a \"b\"".to_vec()));
        assert_eq!(decode_hex(""), None);
        assert_eq!(decode_hex("6"), None);
        assert_eq!(decode_hex("zz"), None);
    }
}
