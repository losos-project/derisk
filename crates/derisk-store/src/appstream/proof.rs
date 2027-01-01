//! Who Flathub says an app is from.

use std::fmt;

/// What proved that an app is its developer's.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum VerifiedBy {
    /// Nothing did, or it is not said.
    #[default]
    Unsaid,
    /// Their website, by its host.
    Website(String),
    /// Their account.
    Account {
        /// What it is called.
        name: String,
        /// Where it is, as Flathub writes it: `github`.
        provider: String,
    },
}

impl VerifiedBy {
    /// The page of their account.
    pub(crate) fn page(&self) -> Option<String> {
        let Self::Account { name, provider } = self else {
            return None;
        };
        let host = match provider.as_str() {
            "github" => "github.com",
            "gitlab" => "gitlab.com",
            "gnome" => "gitlab.gnome.org",
            "kde" => "invent.kde.org",
            _ => return None,
        };
        Some(format!("https://{host}/{name}"))
    }
}

/// As `example.org` or `sam on GitHub`.
impl fmt::Display for VerifiedBy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsaid => Ok(()),
            Self::Website(host) => f.write_str(host),
            Self::Account { name, provider } => {
                let provider = match provider.as_str() {
                    "github" => "GitHub",
                    "gitlab" => "GitLab",
                    "gnome" => "GNOME",
                    "kde" => "KDE",
                    other => other,
                };
                write!(f, "{name} on {provider}")
            }
        }
    }
}

/// One thing Flathub says of it, in `<custom>`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Proof {
    Verified,
    Website,
    LoginName,
    LoginProvider,
}

impl Proof {
    pub(super) fn named(key: &str) -> Option<Self> {
        Some(match key.strip_prefix("flathub::verification::")? {
            "verified" => Self::Verified,
            "website" => Self::Website,
            "login_name" => Self::LoginName,
            "login_provider" => Self::LoginProvider,
            _ => return None,
        })
    }
}

/// All it says of that.
#[derive(Debug, Default)]
pub(super) struct Verification {
    pub(super) verified: bool,
    website: String,
    login: String,
    provider: String,
}

impl Verification {
    pub(super) fn tell(&mut self, proof: Proof, text: String) {
        match proof {
            Proof::Verified => self.verified = text == "true",
            Proof::Website => self.website = text,
            Proof::LoginName => self.login = text,
            Proof::LoginProvider => self.provider = text,
        }
    }

    /// The website or the account its developer proved to be theirs.
    pub(super) fn by(self) -> VerifiedBy {
        if !self.verified {
            VerifiedBy::Unsaid
        } else if !self.login.is_empty() {
            VerifiedBy::Account {
                name: self.login,
                provider: self.provider,
            }
        } else if !self.website.is_empty() {
            VerifiedBy::Website(self.website)
        } else {
            VerifiedBy::Unsaid
        }
    }
}
