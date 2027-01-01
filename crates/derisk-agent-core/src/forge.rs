//! Pull requests on GitHub, merge requests on GitLab, and pull requests on
//! Forgejo and Gitea, read from whichever forge a folder's `origin` points at.

// Runs `git` on the calling thread; callers are background threads.

mod pulls;
mod remote;

use std::time::Duration;

use serde::{Deserialize, Serialize};

pub use pulls::open_pull_requests;
pub use remote::{parse_remote, repo_for_folder};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Forge {
    GitHub,
    GitLab,
    /// Forgejo and Gitea share one API.
    Forgejo,
}

impl Forge {
    /// What the forge calls a change proposal.
    #[must_use]
    pub fn noun(self) -> &'static str {
        match self {
            Self::GitHub | Self::Forgejo => "pull request",
            Self::GitLab => "merge request",
        }
    }

    /// What the forge writes before a proposal's number.
    #[must_use]
    pub fn sigil(self) -> &'static str {
        match self {
            Self::GitHub | Self::Forgejo => "#",
            Self::GitLab => "!",
        }
    }

    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::GitHub => "GitHub",
            Self::GitLab => "GitLab",
            Self::Forgejo => "Forgejo",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ForgeRepo {
    pub forge: Forge,
    pub host: String,
    /// `owner/name`, or a GitLab group path such as `group/subgroup/name`.
    pub path: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PullRequest {
    pub number: u64,
    pub title: String,
    pub author: String,
    pub url: String,
    pub draft: bool,
    pub branch: String,
}

/// An HTTP client that trusts the system's certificate store (and
/// `SSL_CERT_FILE`), so a forge behind a company or distribution CA works, and
/// that goes through `HTTPS_PROXY` when one is set.
#[must_use]
pub fn http_agent(timeout: Duration) -> ureq::Agent {
    ureq::Agent::config_builder()
        .tls_config(
            ureq::tls::TlsConfig::builder()
                .root_certs(ureq::tls::RootCerts::PlatformVerifier)
                .build(),
        )
        .timeout_global(Some(timeout))
        .build()
        .into()
}
