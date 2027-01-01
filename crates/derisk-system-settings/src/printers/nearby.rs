//! The printers on the network that this computer does not print to yet.
//!
//! Printers announce themselves over mDNS as `_ipps._tcp` or `_ipp._tcp`
//! (`AirPrint`, IPP Everywhere). systemd-resolved listens for it, and is asked
//! through `varlinkctl`. Anybody on the network can announce anything, so
//! only what an address and a name can be made of is taken.

use serde_json::{Value, json};

use super::Printer;
use crate::admin::Program;

/// A printer that could be added.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Nearby {
    /// What it calls itself.
    pub name: String,
    /// Where it is, if somebody told it.
    pub place: String,
    /// The addresses it can be reached at, the encrypted one first.
    pub addresses: Vec<String>,
}

/// How a printer is spoken to.
#[derive(Clone, Copy)]
enum Scheme {
    Ipps,
    Ipp,
}

impl Scheme {
    const fn name(self) -> &'static str {
        match self {
            Self::Ipps => "ipps",
            Self::Ipp => "ipp",
        }
    }
}

impl Nearby {
    /// How long the network is listened to, in seconds.
    const LISTEN: u8 = 4;
    /// As much of a name as a row shows.
    const LONGEST: usize = 60;
    const RESOLVED: &str = "/run/systemd/resolve/io.systemd.Resolve";

    /// Every printer that answers on the network.
    pub(super) fn look() -> Vec<Self> {
        let [ipps, ipp] = [Scheme::Ipps, Scheme::Ipp].map(|scheme| {
            std::thread::spawn(move || {
                let heard = Self::ask(Some(Self::LISTEN), "BrowseServices", &Self::kind(scheme));
                let names = Self::names(&heard);
                names
                    .iter()
                    .filter_map(|name| {
                        let mut service = Self::kind(scheme);
                        service["name"] = json!(name);
                        Self::read(scheme, name, &Self::ask(None, "ResolveService", &service))
                    })
                    .collect::<Vec<Self>>()
            })
        });
        let mut all = ipps.join().unwrap_or_default();
        for found in ipp.join().unwrap_or_default() {
            Self::merge(&mut all, found);
        }
        all.sort_by_key(|found| found.name.to_lowercase());
        all
    }

    fn kind(scheme: Scheme) -> Value {
        json!({"domain": "local", "type": format!("_{}._tcp", scheme.name())})
    }

    /// What resolved answers, or keeps saying for some `seconds`.
    fn ask(seconds: Option<u8>, method: &str, parameters: &Value) -> String {
        let method = format!("io.systemd.Resolve.{method}");
        let parameters = parameters.to_string();
        let mut argv = vec!["varlinkctl", "call", "--json=short"];
        argv.extend(seconds.map(|_| "--more"));
        argv.extend([Self::RESOLVED, &method, &parameters]);
        match seconds {
            Some(seconds) => Program::overheard(seconds, &argv),
            None => Program::stdout(&argv).unwrap_or_default(),
        }
    }

    /// The services that are there after all that was `heard`, a line for
    /// each time some came or went.
    fn names(heard: &str) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();
        for line in heard.lines() {
            let said: Value = serde_json::from_str(line).unwrap_or_default();
            for service in said["browserServiceData"].as_array().into_iter().flatten() {
                let Some(name) = service["name"].as_str() else {
                    continue;
                };
                let known = names.iter().position(|known| known == name);
                match (service["updateFlag"].as_str(), known) {
                    (Some("added"), None) => names.push(name.to_owned()),
                    (Some("removed"), Some(at)) => drop(names.remove(at)),
                    _ => {}
                }
            }
        }
        names
    }

    /// The printer `service`, from what resolved says of it.
    fn read(scheme: Scheme, service: &str, resolved: &str) -> Option<Self> {
        let said: Value = serde_json::from_str(resolved).ok()?;
        let at = said["services"].as_array()?.first()?;
        let text = |key: &str| {
            let all = said["txt"].as_array().into_iter().flatten();
            all.filter_map(Value::as_str)
                .find_map(|entry| entry.strip_prefix(key)?.strip_prefix('='))
                .unwrap_or_default()
        };
        let (host, path) = (at["hostname"].as_str()?, text("rp"));
        // The fax a printer has is a printer of its own to CUPS.
        if !Self::plain(host, ".-") || !Self::plain(path, ".-_/") || path.contains("faxout") {
            return None;
        }
        let (scheme, port) = (scheme.name(), at["port"].as_u64()?);
        Some(Self {
            name: Self::tidy(service),
            place: Self::tidy(text("note")),
            addresses: vec![format!("{scheme}://{host}:{port}/{path}")],
        })
    }

    /// The printer at an address somebody typed: a whole one, or the name or
    /// number the printer has on the network.
    #[must_use]
    pub fn typed(address: &str) -> Option<Self> {
        let address = address.trim();
        let (scheme, rest) = address.split_once("://").unwrap_or(("", address));
        let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
        let schemes: &[&str] = match scheme {
            "" => &["ipps", "ipp"],
            "ipp" | "ipps" => &[scheme],
            _ => return None,
        };
        if host.is_empty() || !Self::plain(host, ".-:[]") || !Self::plain(path, ".-_/") {
            return None;
        }
        let path = if path.is_empty() { "ipp/print" } else { path };
        Some(Self {
            name: host.to_owned(),
            place: String::new(),
            addresses: schemes
                .iter()
                .map(|scheme| format!("{scheme}://{host}/{path}"))
                .collect(),
        })
    }

    /// Adds `found`, which may be one of `all` at another address.
    fn merge(all: &mut Vec<Self>, found: Self) {
        match all.iter_mut().find(|known| known.name == found.name) {
            Some(known) => known.addresses.extend(found.addresses),
            None => all.push(found),
        }
    }

    /// Whether `printer` is this one.
    #[must_use]
    pub fn is(&self, printer: &Printer) -> bool {
        self.addresses.contains(&printer.device)
    }

    fn plain(text: &str, marks: &str) -> bool {
        text.chars()
            .all(|c| c.is_ascii_alphanumeric() || marks.contains(c))
    }

    fn tidy(name: &str) -> String {
        let printed = name.chars().filter(|c| !c.is_control());
        printed.take(Self::LONGEST).collect()
    }
}

#[cfg(test)]
mod tests;
