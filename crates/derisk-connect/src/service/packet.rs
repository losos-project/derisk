//! KDE Connect's packets: one JSON object a line.

use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

/// What a packet is about, by the name it has on the wire.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    /// Who a device is.
    Identity,
    /// Asks for a pairing, agrees to one or ends one.
    Pair,
    /// A file, which comes over a connection of its own.
    Share,
    /// Whether the screen is locked.
    Lock,
    /// Asks for that, or for the screen to be locked.
    LockRequest,
    /// How this computer is.
    Status,
    /// Asks for that, or for a system to be started or stopped.
    StatusRequest,
}

impl Kind {
    /// Every kind that this computer knows.
    const fn all() -> [Self; 7] {
        [
            Self::Identity,
            Self::Pair,
            Self::Share,
            Self::Lock,
            Self::LockRequest,
            Self::Status,
            Self::StatusRequest,
        ]
    }

    /// What a phone may send here once it is paired.
    #[must_use]
    pub const fn understood() -> [Self; 3] {
        [Self::Share, Self::LockRequest, Self::StatusRequest]
    }

    /// What this computer sends to a paired phone.
    #[must_use]
    pub const fn sent() -> [Self; 2] {
        [Self::Lock, Self::Status]
    }

    /// Its name on the wire.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Identity => "kdeconnect.identity",
            Self::Pair => "kdeconnect.pair",
            Self::Share => "kdeconnect.share.request",
            Self::Lock => "kdeconnect.lock",
            Self::LockRequest => "kdeconnect.lock.request",
            Self::Status => "kdeconnect.losos.status",
            Self::StatusRequest => "kdeconnect.losos.request",
        }
    }
}

/// Where a packet's file is fetched from.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct Transfer {
    port: u16,
}

/// One packet.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Packet {
    /// When it was made, which some versions send as text. Nothing reads it.
    #[serde(default)]
    id: Value,
    #[serde(rename = "type")]
    name: String,
    #[serde(default)]
    body: Map<String, Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    payload_size: Option<i64>,
    /// KDE Connect on a computer sends an empty one with every packet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    payload_transfer_info: Option<Value>,
}

impl Packet {
    /// A packet of `kind` saying `body`, which has to be a JSON object.
    #[must_use]
    pub fn new(kind: Kind, body: Value) -> Self {
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        let body = match body {
            Value::Object(body) => body,
            _ => Map::new(),
        };
        Self {
            id: json!(now.map_or(0, |now| now.as_secs() * 1000)),
            name: kind.name().to_owned(),
            body,
            payload_size: None,
            payload_transfer_info: None,
        }
    }

    /// The packet in one line, without or with the newline that ends it.
    ///
    /// # Errors
    /// When it is not a packet.
    pub fn read(line: &[u8]) -> serde_json::Result<Self> {
        serde_json::from_slice(line)
    }

    /// Its line, with the newline that ends it.
    #[must_use]
    pub fn line(&self) -> Vec<u8> {
        let mut line = serde_json::to_vec(self).unwrap_or_default();
        line.push(b'\n');
        line
    }

    /// What it is about, if this computer knows such packets.
    #[must_use]
    pub fn kind(&self) -> Option<Kind> {
        Kind::all()
            .into_iter()
            .find(|kind| kind.name() == self.name)
    }

    /// The text in `field`.
    #[must_use]
    pub fn text(&self, field: &str) -> Option<&str> {
        self.body.get(field)?.as_str()
    }

    /// Whether `field` is there and true.
    #[must_use]
    pub fn says(&self, field: &str) -> bool {
        self.body.get(field).and_then(Value::as_bool) == Some(true)
    }

    /// The whole number in `field`.
    #[must_use]
    pub fn number(&self, field: &str) -> Option<i64> {
        self.body.get(field)?.as_i64()
    }

    /// Whether the list in `field` has the name of `kind` in it.
    #[must_use]
    pub fn lists(&self, field: &str, kind: Kind) -> bool {
        let list = self.body.get(field).and_then(Value::as_array);
        list.is_some_and(|list| list.iter().any(|name| name == kind.name()))
    }

    /// The port its file is fetched from, and the file's length unless the
    /// phone does not know it.
    #[must_use]
    pub fn payload(&self) -> Option<(u16, Option<u64>)> {
        let transfer = self.payload_transfer_info.clone()?;
        let Transfer { port } = serde_json::from_value(transfer).ok()?;
        let length = self.payload_size.and_then(|size| u64::try_from(size).ok());
        Some((port, length))
    }
}

#[cfg(test)]
mod tests;
