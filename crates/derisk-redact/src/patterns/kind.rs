//! The kinds of secret, and their names.

/// What kind of secret a match is, for saying what was blacked out.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Kind {
    /// A password field, or the value after a word such as "Password:".
    Password,
    /// An email address.
    Email,
    /// A payment card number.
    Card,
    /// An IBAN.
    Iban,
    /// An API key, token, private key or other credential.
    Key,
    /// A Tor onion address.
    Onion,
    /// A cryptocurrency address.
    Wallet,
    /// A phone number in international form.
    Phone,
    /// A public IP address.
    Address,
    /// A window that is all secrets, such as a password manager's.
    Window,
}

impl Kind {
    /// Every kind, in the order they are listed to the person.
    pub const ALL: [Self; 10] = [
        Self::Password,
        Self::Key,
        Self::Card,
        Self::Iban,
        Self::Email,
        Self::Phone,
        Self::Onion,
        Self::Wallet,
        Self::Address,
        Self::Window,
    ];

    /// A plural noun for the kind, as in "2 emails".
    #[must_use]
    pub fn plural(self) -> &'static str {
        match self {
            Self::Password => "passwords",
            Self::Email => "emails",
            Self::Card => "card numbers",
            Self::Iban => "IBANs",
            Self::Key => "keys",
            Self::Onion => "onion addresses",
            Self::Wallet => "wallet addresses",
            Self::Phone => "phone numbers",
            Self::Address => "IP addresses",
            Self::Window => "windows",
        }
    }

    /// A singular noun for the kind, as in "1 email".
    #[must_use]
    pub fn singular(self) -> &'static str {
        match self {
            Self::Password => "password",
            Self::Email => "email",
            Self::Card => "card number",
            Self::Iban => "IBAN",
            Self::Key => "key",
            Self::Onion => "onion address",
            Self::Wallet => "wallet address",
            Self::Phone => "phone number",
            Self::Address => "IP address",
            Self::Window => "window",
        }
    }
}
