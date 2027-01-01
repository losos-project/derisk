//! Addresses that strangers give, and which of them are followed.

use std::fmt;

/// An `https` address of a server on the internet. Nothing else is ever one,
/// so no profile can send the Store to a printer or a router.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Address {
    host: String,
    /// What comes after the host: a slash at least.
    path: String,
}

impl Address {
    /// Reads `text`. An `http` address is asked for over `https`.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        let (scheme, rest) = text.trim().split_once("://")?;
        if !["http", "https"].contains(&scheme.to_ascii_lowercase().as_str()) {
            return None;
        }
        let rest = rest.split('#').next().unwrap_or_default();
        let end = rest.find(['/', '?']).unwrap_or(rest.len());
        let (host, path) = rest.split_at(end);
        let host = host.to_ascii_lowercase();
        let slash = if path.starts_with('/') { "" } else { "/" };
        Self::is_public(&host).then(|| Self {
            path: format!("{slash}{}", Self::encoded(path)),
            host,
        })
    }

    /// The address that `link` leads to from a page at this one.
    #[must_use]
    pub fn join(&self, link: &str) -> Option<Self> {
        let link = link.trim();
        if link.starts_with("//") {
            return Self::new(&format!("https:{link}"));
        }
        let first = link.split(['/', '?', '#']).next().unwrap_or_default();
        if first.contains(':') {
            return Self::new(link);
        }
        if link.is_empty() || link.starts_with('#') {
            return None;
        }
        let host = &self.host;
        if link.starts_with('/') {
            return Self::new(&format!("https://{host}{link}"));
        }
        let path = self.path.split('?').next().unwrap_or_default();
        let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
        let link = link.trim_start_matches("./");
        Self::new(&format!("https://{host}{folder}/{link}"))
    }

    /// The server's name.
    #[must_use]
    pub fn host(&self) -> &str {
        &self.host
    }

    /// The server's name, without a `www` that says nothing.
    #[must_use]
    pub fn site(&self) -> &str {
        self.host.strip_prefix("www.").unwrap_or(&self.host)
    }

    /// The parts of its path.
    pub fn parts(&self) -> impl Iterator<Item = &str> {
        let path = self.path.split('?').next().unwrap_or_default();
        path.split('/').filter(|part| !part.is_empty())
    }

    /// What it asks for after its path.
    pub(crate) fn query(&self) -> &str {
        self.path.split_once('?').map_or("", |(_, query)| query)
    }

    /// Whether both are on one site, `www.example.org` and `app.example.org`
    /// being on `example.org`.
    #[must_use]
    pub fn is_near(&self, other: &Self) -> bool {
        let (one, two) = (self.site(), other.site());
        let under = |long: &str, short: &str| {
            let start = long.strip_suffix(short);
            start.is_some_and(|start| start.is_empty() || start.ends_with('.'))
        };
        under(one, two) || under(two, one)
    }

    /// Names that only mean something on a network at home, numbers, ports
    /// and passwords are all refused.
    fn is_public(host: &str) -> bool {
        let local = [
            "local",
            "localhost",
            "internal",
            "intranet",
            "lan",
            "home",
            "arpa",
            "onion",
        ];
        let plain = |letter: char| letter.is_ascii_alphanumeric() || letter == '-';
        let labels: Vec<&str> = host.split('.').collect();
        let named = |last: &&str| {
            last.starts_with(|first: char| first.is_ascii_alphabetic()) && !local.contains(last)
        };
        labels.len() > 1
            && labels.last().is_some_and(named)
            && labels
                .iter()
                .all(|label| !label.is_empty() && label.chars().all(plain))
    }

    /// What may not stand in an address as it is.
    fn encoded(path: &str) -> String {
        let keep = |byte: u8| byte.is_ascii_graphic() && !b"\"<>\\^`{|}".contains(&byte);
        let mut encoded = String::new();
        for byte in path.bytes() {
            if keep(byte) {
                encoded.push(char::from(byte));
            } else {
                encoded.extend(["%", &format!("{byte:02X}")]);
            }
        }
        encoded
    }
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "https://{}{}", self.host, self.path)
    }
}
