//! What a request says beside its arguments.

use std::collections::HashMap;

use ashpd::zbus::{OwnedVariant, wire::Type};
use serde::{Deserialize, Deserializer};

/// A request's `a{sv}`. One of the wrong type is as good as none.
#[derive(Type)]
#[zbus(crate = "ashpd::zbus::wire", signature = "a{sv}")]
pub(crate) struct Options(HashMap<String, OwnedVariant>);

impl Options {
    /// Takes the option `name` out, as what the portal says it is.
    pub(crate) fn take<Value>(&mut self, name: &str) -> Option<Value>
    where
        Value: TryFrom<OwnedVariant>,
    {
        Value::try_from(self.0.remove(name)?).ok()
    }

    /// The text of the option `name`, or nothing.
    pub(crate) fn text(&mut self, name: &str) -> String {
        self.take(name).unwrap_or_default()
    }
}

impl<'de> Deserialize<'de> for Options {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        HashMap::deserialize(deserializer).map(Self)
    }
}
