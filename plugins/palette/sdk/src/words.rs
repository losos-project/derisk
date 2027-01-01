//! A plugin's text in the language of the computer.

use crate::bindings::derisk::palette::words;

/// Text derisk looks a translation up for. Use it through [`t!`](crate::t).
pub struct Words;

impl Words {
    /// `english` in the computer's language, or as it is if nobody translated
    /// it. A test runs without derisk, and reads English.
    #[must_use]
    pub fn of(english: &str) -> String {
        if cfg!(target_family = "wasm") {
            words::of(english)
        } else {
            english.to_owned()
        }
    }

    /// The same, with a value for each `%{name}`.
    #[must_use]
    pub fn filled(english: &str, values: &[(&str, &dyn ToString)]) -> String {
        let fill = |text: String, (name, value): &(&str, &dyn ToString)| {
            text.replace(&format!("%{{{name}}}"), &value.to_string())
        };
        values.iter().fold(Self::of(english), fill)
    }
}

/// The text in the computer's language, with the values it names, as in
/// `t!("Start %{name}", name = machine.name)`.
#[macro_export]
macro_rules! t {
    ($english:literal) => {
        $crate::Words::of($english)
    };
    ($english:literal, $($name:ident $(= $value:expr)?),+ $(,)?) => {
        $crate::Words::filled(
            $english,
            &[$((::core::stringify!($name), &$crate::value!($name $(= $value)?))),+],
        )
    };
}

/// A value of [`t!`]: the one given, or the variable of that name.
#[doc(hidden)]
#[macro_export]
macro_rules! value {
    ($name:ident) => {
        $name
    };
    ($name:ident = $value:expr) => {
        $value
    };
}
