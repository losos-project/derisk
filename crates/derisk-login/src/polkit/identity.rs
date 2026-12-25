//! Who may authenticate a request.

/// Someone polkit accepts as authenticating the request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Identity {
    /// Their user ID.
    pub uid: u32,
    /// Their user name, which is what the helper is told.
    pub name: String,
}

/// Picks who is asked first: the person at the desktop when polkit accepts
/// them (an action that only needs them to prove it is them, or an
/// administrator acting as themselves), else the first administrator.
#[must_use]
pub fn pick(identities: &[Identity], user: &str) -> usize {
    identities
        .iter()
        .position(|identity| identity.name == user)
        .unwrap_or(0)
}
