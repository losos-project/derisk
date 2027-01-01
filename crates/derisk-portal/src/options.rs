//! What a request says beside its arguments.

use std::collections::HashMap;

use ashpd::zbus::{OwnedVariant, Variant, wire::Type};
use serde::{Deserialize, Deserializer};

/// A request's `a{sv}`. One of the wrong type is as good as none.
#[derive(Default, Type)]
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

    /// Puts what `later` says in place of what was said before.
    pub(crate) fn change(&mut self, later: Self) {
        self.0.extend(later.0);
    }

    /// The text of the option `name`, or nothing.
    pub(crate) fn text(&mut self, name: &str) -> String {
        self.take(name).unwrap_or_default()
    }

    /// The text of the option `name`, which stays, or nothing.
    pub(crate) fn peek(&self, name: &str) -> String {
        self.look(name).unwrap_or_default()
    }

    /// Whether the option `name` is on.
    pub(crate) fn is_on(&self, name: &str) -> bool {
        self.look(name) == Some(true)
    }

    fn look<Value: TryFrom<OwnedVariant>>(&self, name: &str) -> Option<Value> {
        let value = self.0.get(name)?.try_clone().ok()?;
        Value::try_from(value).ok()
    }

    /// All that are left.
    pub(crate) fn into_named(self) -> HashMap<String, Variant<'static>> {
        let options = self.0.into_iter();
        options.map(|(name, value)| (name, value.into())).collect()
    }
}

impl<'de> Deserialize<'de> for Options {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        HashMap::deserialize(deserializer).map(Self)
    }
}
