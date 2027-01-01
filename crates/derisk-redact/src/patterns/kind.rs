//! The kinds of secret, and their names.

use derisk_words::t;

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

    /// How many of the kind there are, as in "1 email" and "2 emails".
    #[must_use]
    pub fn counted(self, count: usize) -> String {
        match count {
            1 => self.one().to_owned(),
            _ => self.several(count),
        }
    }

    fn one(self) -> &'static str {
        match self {
            Self::Password => t!("1 password"),
            Self::Email => t!("1 email"),
            Self::Card => t!("1 card number"),
            Self::Iban => t!("1 IBAN"),
            Self::Key => t!("1 key"),
            Self::Onion => t!("1 onion address"),
            Self::Wallet => t!("1 wallet address"),
            Self::Phone => t!("1 phone number"),
            Self::Address => t!("1 IP address"),
            Self::Window => t!("1 window"),
        }
    }

    fn several(self, count: usize) -> String {
        match self {
            Self::Password => t!("%{count} passwords", count),
            Self::Email => t!("%{count} emails", count),
            Self::Card => t!("%{count} card numbers", count),
            Self::Iban => t!("%{count} IBANs", count),
            Self::Key => t!("%{count} keys", count),
            Self::Onion => t!("%{count} onion addresses", count),
            Self::Wallet => t!("%{count} wallet addresses", count),
            Self::Phone => t!("%{count} phone numbers", count),
            Self::Address => t!("%{count} IP addresses", count),
            Self::Window => t!("%{count} windows", count),
        }
    }
}
