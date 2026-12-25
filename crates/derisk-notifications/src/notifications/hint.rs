//! Reading the hints an app sends with a notification.

use derisk_shell::notification_stack::Hint;
use zbus::Variant;

/// A hint's variant as [`Hint`]: every integer width as one, since apps do
/// not agree on them, and a variant inside a variant (which some bindings
/// send) unwrapped.
pub(super) fn hint(value: &Variant<'_>) -> Hint {
    match value {
        Variant::Bool(b) => Hint::Bool(*b),
        Variant::U8(n) => Hint::Int(i64::from(*n)),
        Variant::I16(n) => Hint::Int(i64::from(*n)),
        Variant::U16(n) => Hint::Int(i64::from(*n)),
        Variant::I32(n) => Hint::Int(i64::from(*n)),
        Variant::U32(n) => Hint::Int(i64::from(*n)),
        Variant::I64(n) => Hint::Int(*n),
        Variant::U64(n) => Hint::Int(i64::try_from(*n).unwrap_or(i64::MAX)),
        Variant::Str(s) => Hint::Str(s.as_str().to_owned()),
        Variant::Variant(inner) => hint(inner),
        _ => Hint::Other,
    }
}
