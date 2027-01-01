//! What resolved's answers say: which phones there are, and where.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV6};

use serde_json::{Value, json};

/// A phone's announcement on one network, over IPv4 or IPv6. A phone is
/// often announced several times at once.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Instance {
    name: String,
    kind: String,
    domain: String,
    interface: i64,
    family: i64,
}

impl Instance {
    /// What to ask resolved to find out where it is.
    #[must_use]
    pub fn question(&self) -> Value {
        json!({
            "name": self.name,
            "type": self.kind,
            "domain": self.domain,
            "ifindex": self.interface,
            "family": self.family,
        })
    }

    fn read(item: &Value) -> Option<Self> {
        let text = |key: &str| Some(item.get(key)?.as_str()?.to_owned());
        let number = |key: &str| item.get(key)?.as_i64();
        Some(Self {
            name: text("name")?,
            kind: text("type")?,
            domain: text("domain")?,
            interface: number("ifindex")?,
            family: number("family")?,
        })
    }
}

/// News of an announcement.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Seen {
    /// It is there.
    Came(Instance),
    /// It is not there any more.
    Went(Instance),
}

impl Seen {
    /// What one answer says.
    pub fn read(answer: &Value) -> impl Iterator<Item = Self> + '_ {
        let items = answer.get("browserServiceData").and_then(Value::as_array);
        items.into_iter().flatten().filter_map(|item| {
            let instance = Instance::read(item)?;
            match item.get("updateFlag")?.as_str()? {
                "added" => Some(Self::Came(instance)),
                "removed" => Some(Self::Went(instance)),
                _ => None,
            }
        })
    }
}

/// Where a phone is, and what it says of itself.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Service {
    addresses: Vec<SocketAddr>,
    words: Vec<String>,
}

impl Service {
    /// Reads what resolved says of a service.
    #[must_use]
    pub fn read(answer: &Value) -> Option<Self> {
        let service = answer.get("services")?.as_array()?.first()?;
        let port = u16::try_from(service.get("port")?.as_u64()?).ok()?;
        let addresses = service.get("addresses").and_then(Value::as_array);
        let addresses = addresses.into_iter().flatten();
        let words = answer.get("txt").and_then(Value::as_array);
        let words = words.into_iter().flatten().filter_map(Value::as_str);
        Some(Self {
            addresses: addresses
                .filter_map(|item| Self::address(item, port))
                .collect(),
            words: words.map(str::to_owned).collect(),
        })
    }

    fn address(item: &Value, port: u16) -> Option<SocketAddr> {
        let octets = item.get("address")?.as_array()?.iter();
        let octets = octets.map(|octet| u8::try_from(octet.as_u64()?).ok());
        let octets: Vec<u8> = octets.collect::<Option<_>>()?;
        if let Ok(four) = <[u8; 4]>::try_from(octets.as_slice()) {
            return Some((IpAddr::V4(Ipv4Addr::from(four)), port).into());
        }
        let six = Ipv6Addr::from(<[u8; 16]>::try_from(octets).ok()?);
        // A link-local address means nothing without its interface.
        let interface = item.get("ifindex").and_then(Value::as_u64);
        let scope = interface.filter(|_| six.is_unicast_link_local());
        let scope = scope.and_then(|index| u32::try_from(index).ok());
        Some(SocketAddrV6::new(six, port, 0, scope.unwrap_or(0)).into())
    }

    /// Where it may be called, in resolved's order.
    #[must_use]
    pub const fn addresses(&self) -> &[SocketAddr] {
        self.addresses.as_slice()
    }

    /// What its record has as `key`.
    #[must_use]
    pub fn word(&self, key: &str) -> Option<&str> {
        let words = self.words.iter().filter_map(|word| word.split_once('='));
        words
            .filter(|(name, _)| *name == key)
            .map(|(_, value)| value)
            .next()
    }

    /// Whether it is a phone or a tablet, and not another computer.
    #[must_use]
    pub fn handheld(&self) -> bool {
        matches!(self.word("type"), Some("phone" | "tablet"))
    }
}

#[cfg(test)]
mod tests;
