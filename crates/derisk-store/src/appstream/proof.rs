//! Who Flathub says an app is from.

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
    pub(super) fn by(self) -> String {
        if !self.verified || self.login.is_empty() {
            return if self.verified {
                self.website
            } else {
                String::new()
            };
        }
        let provider = match self.provider.as_str() {
            "github" => "GitHub",
            "gitlab" => "GitLab",
            "gnome" => "GNOME",
            "kde" => "KDE",
            other => other,
        };
        format!("{} on {provider}", self.login)
    }
}
