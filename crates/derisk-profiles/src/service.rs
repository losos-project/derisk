//! Where people have accounts.

/// A place on the internet where a developer posts.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Service {
    /// A website of their own.
    Website,
    /// github.com.
    GitHub,
    /// gitlab.com, or a project's own GitLab.
    GitLab,
    /// Codeberg, or another server that runs Forgejo.
    Forgejo,
    /// Any server that runs Mastodon.
    Mastodon,
    /// Bluesky.
    Bluesky,
    /// Medium.
    Medium,
    /// X, once Twitter.
    X,
    /// `YouTube`.
    YouTube,
    /// Instagram.
    Instagram,
    /// Facebook.
    Facebook,
    /// Threads.
    Threads,
    /// `TikTok`.
    TikTok,
    /// `LinkedIn`.
    LinkedIn,
}

impl Service {
    /// The service that `site` belongs to, when its name tells.
    pub(crate) fn of(site: &str) -> Option<Self> {
        Some(match site {
            "github.com" => Self::GitHub,
            "framagit.org" | "invent.kde.org" | "salsa.debian.org" => Self::GitLab,
            "codeberg.org" | "code.forgejo.org" => Self::Forgejo,
            "bsky.app" => Self::Bluesky,
            "medium.com" => Self::Medium,
            "x.com" | "twitter.com" | "mobile.twitter.com" => Self::X,
            "youtube.com" | "m.youtube.com" => Self::YouTube,
            "instagram.com" => Self::Instagram,
            "facebook.com" => Self::Facebook,
            "threads.net" | "threads.com" => Self::Threads,
            "tiktok.com" => Self::TikTok,
            "linkedin.com" => Self::LinkedIn,
            site if site.starts_with("gitlab.") => Self::GitLab,
            _ => return None,
        })
    }

    /// What it is called.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Website => "Website",
            Self::GitHub => "GitHub",
            Self::GitLab => "GitLab",
            Self::Forgejo => "Forgejo",
            Self::Mastodon => "Mastodon",
            Self::Bluesky => "Bluesky",
            Self::Medium => "Medium",
            Self::X => "X",
            Self::YouTube => "YouTube",
            Self::Instagram => "Instagram",
            Self::Facebook => "Facebook",
            Self::Threads => "Threads",
            Self::TikTok => "TikTok",
            Self::LinkedIn => "LinkedIn",
        }
    }

    /// Whether code is kept there.
    #[must_use]
    pub const fn is_forge(self) -> bool {
        matches!(self, Self::GitHub | Self::GitLab | Self::Forgejo)
    }
}
