//! What is announced on the network over mDNS, as systemd-resolved knows it,
//! asked with `varlinkctl`.

use serde_json::{Value, json};

use crate::admin::Program;

/// The numbers resolved is given.
enum Number {
    /// How many seconds the network is listened to: printers that sleep miss
    /// the first question, and resolved asks again after one second.
    Listen = 3,
    /// What DNS calls a record that points to a name.
    Pointer = 12,
}

/// The services of one type.
pub(super) struct Services {
    kind: String,
}

impl Services {
    /// Those of `kind`, such as `_ipp._tcp`.
    pub(super) const fn of(kind: String) -> Self {
        Self { kind }
    }

    /// The name of every one that is there.
    ///
    /// Browsing has resolved ask the network, and its cache is read then. What
    /// browsing says is not used: it stays silent while the question of the
    /// one before is open. That question ends the first read, so there are two.
    pub(super) fn names(&self) -> Vec<String> {
        let browse = json!({"domain": "local", "type": self.kind}).to_string();
        Program::overheard(
            Number::Listen as u8,
            &Self::call("BrowseServices", &browse, true),
        );
        let pointers = json!({"name": self.domain(), "type": Number::Pointer as u8});
        let reads = std::iter::repeat_with(|| Self::ask("ResolveRecord", &pointers)).take(2);
        let names = reads.map(|answer| self.read(&answer));
        names
            .into_iter()
            .find(|names| !names.is_empty())
            .unwrap_or_default()
    }

    /// What resolved says of the one called `name`.
    pub(super) fn resolve(&self, name: &str) -> String {
        let service = json!({"domain": "local", "type": self.kind, "name": name});
        Self::ask("ResolveService", &service)
    }

    fn domain(&self) -> String {
        format!("{}.local", self.kind)
    }

    fn ask(method: &str, parameters: &Value) -> String {
        let parameters = parameters.to_string();
        Program::stdout(&Self::call(method, &parameters, false)).unwrap_or_default()
    }

    fn call<'a>(method: &str, parameters: &'a str, more: bool) -> Vec<std::borrow::Cow<'a, str>> {
        let mut argv = vec!["varlinkctl".into(), "call".into(), "--json=short".into()];
        argv.extend(more.then(|| "--more".into()));
        argv.push("/run/systemd/resolve/io.systemd.Resolve".into());
        argv.push(format!("io.systemd.Resolve.{method}").into());
        argv.push(parameters.into());
        argv
    }

    /// The names the records in `answer` point to.
    pub(super) fn read(&self, answer: &str) -> Vec<String> {
        let said: Value = serde_json::from_str(answer).unwrap_or_default();
        let end = format!(".{}", self.domain());
        let mut names: Vec<String> = said["rrs"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|record| record["rr"]["name"].as_str()?.strip_suffix(&end))
            .map(Self::unescape)
            .collect();
        names.sort();
        names.dedup();
        names
    }

    /// `label` as it was announced. DNS writes a byte that is no letter or
    /// digit as `\032`, and a dot or a backslash as itself after another.
    fn unescape(label: &str) -> String {
        let mut bytes = Vec::new();
        let mut rest = label.as_bytes();
        while let [first, after @ ..] = rest {
            rest = after;
            match after {
                [hundreds, tens, ones, after @ ..]
                    if *first == b'\\' && hundreds.is_ascii_digit() =>
                {
                    let number = [*hundreds, *tens, *ones];
                    let number = std::str::from_utf8(&number).ok();
                    bytes.extend(number.and_then(|number| number.parse::<u8>().ok()));
                    rest = after;
                }
                [plain, after @ ..] if *first == b'\\' => {
                    bytes.push(*plain);
                    rest = after;
                }
                _ => bytes.push(*first),
            }
        }
        String::from_utf8_lossy(&bytes).into_owned()
    }
}
