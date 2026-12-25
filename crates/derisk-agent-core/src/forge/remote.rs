//! Which forge and repository a git remote names.

use std::{path::Path, process::Command};

use miette::{Context as _, IntoDiagnostic as _, Result, bail};

use super::{Forge, ForgeRepo};

/// Which forge serves `url`, from the host name. Self-hosted instances are
/// recognised when their host says what they run (`gitlab.example.com`,
/// `forgejo.example.org`), or through `DERISK_AGENT_FORGE_<HOST>` set to `github`,
/// `gitlab` or `forgejo`, with the host's dots and dashes as underscores.
#[must_use]
pub fn parse_remote(url: &str) -> Option<ForgeRepo> {
    let url = url.trim();
    let rest = if let Some(rest) = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .or_else(|| url.strip_prefix("ssh://"))
        .or_else(|| url.strip_prefix("git://"))
    {
        rest.to_owned()
    } else {
        // scp-like `git@host:owner/repo.git`.
        let (host, path) = url.split_once(':')?;
        format!("{host}/{path}")
    };
    let rest = rest
        .rsplit_once('@')
        .map_or(rest.as_str(), |(_, rest)| rest);
    let (host, path) = rest.split_once('/')?;
    let host = host.split(':').next()?.to_ascii_lowercase();
    let path = path.trim_end_matches('/').trim_end_matches(".git");
    if path.split('/').filter(|part| !part.is_empty()).count() < 2 {
        return None;
    }
    Some(ForgeRepo {
        forge: forge_for_host(&host)?,
        host,
        path: path.to_owned(),
    })
}

fn forge_for_host(host: &str) -> Option<Forge> {
    let variable = format!(
        "DERISK_AGENT_FORGE_{}",
        host.replace(['.', '-'], "_").to_ascii_uppercase()
    );
    if let Ok(forge) = std::env::var(variable) {
        return match forge.to_ascii_lowercase().as_str() {
            "github" => Some(Forge::GitHub),
            "gitlab" => Some(Forge::GitLab),
            "forgejo" | "gitea" => Some(Forge::Forgejo),
            _ => None,
        };
    }
    if host == "github.com" {
        Some(Forge::GitHub)
    } else if host == "gitlab.com" || host.contains("gitlab") {
        Some(Forge::GitLab)
    } else if host == "codeberg.org" || host.contains("forgejo") || host.contains("gitea") {
        Some(Forge::Forgejo)
    } else {
        None
    }
}

/// The forge repository behind `folder`'s `origin` remote.
///
/// # Errors
/// When git cannot be run, there is no such remote, or its forge is unknown.
pub fn repo_for_folder(folder: &Path) -> Result<ForgeRepo> {
    let output = Command::new("git")
        .arg("-C")
        .arg(folder)
        .args(["remote", "get-url", "origin"])
        .output()
        .into_diagnostic()
        .context("running git")?;
    if !output.status.success() {
        bail!(
            "{} has no origin remote: {}",
            folder.display(),
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    let url = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    parse_remote(&url).with_context(|| format!("{url} is not on a forge the Agent knows"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remotes_resolve_to_their_forge() {
        let github = parse_remote("git@github.com:dasmatus/sonne.git").expect("github");
        assert_eq!(github.forge, Forge::GitHub);
        assert_eq!(github.path, "dasmatus/sonne");

        let gitlab =
            parse_remote("https://gitlab.gnome.org/GNOME/gtk.git").expect("self-hosted gitlab");
        assert_eq!(gitlab.forge, Forge::GitLab);
        assert_eq!(gitlab.host, "gitlab.gnome.org");

        let codeberg = parse_remote("ssh://git@codeberg.org:22/forgejo/forgejo").expect("codeberg");
        assert_eq!(codeberg.forge, Forge::Forgejo);
        assert_eq!(codeberg.path, "forgejo/forgejo");

        let proxied =
            parse_remote("http://user:secret@github.com/dasmatus/derisk").expect("credentials");
        assert_eq!(proxied.path, "dasmatus/derisk");

        assert!(parse_remote("https://example.com/only-one").is_none());
        assert!(parse_remote("https://git.example.com/a/b").is_none());
    }
}
