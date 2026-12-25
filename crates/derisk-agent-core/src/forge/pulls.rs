//! Reading a repository's open pull or merge requests over its forge's REST
//! API.

use std::{process::Command, time::Duration};

use miette::{Context as _, IntoDiagnostic as _, Result};

use super::{Forge, ForgeRepo, PullRequest, http_agent};

/// The open pull or merge requests of `repo`, newest first.
///
/// # Errors
/// When the forge cannot be reached, refuses, or answers with no list.
pub fn open_pull_requests(repo: &ForgeRepo) -> Result<Vec<PullRequest>> {
    let token = token(repo);
    let (url, auth) = match repo.forge {
        Forge::GitHub => {
            let api = if repo.host == "github.com" {
                "https://api.github.com".to_owned()
            } else {
                format!("https://{}/api/v3", repo.host)
            };
            (
                format!("{api}/repos/{}/pulls?state=open&per_page=50", repo.path),
                token.map(|token| ("Authorization", format!("Bearer {token}"))),
            )
        }
        Forge::GitLab => (
            format!(
                "https://{}/api/v4/projects/{}/merge_requests?state=opened&per_page=50",
                repo.host,
                repo.path.replace('/', "%2F")
            ),
            token.map(|token| ("PRIVATE-TOKEN", token)),
        ),
        Forge::Forgejo => (
            format!(
                "https://{}/api/v1/repos/{}/pulls?state=open&limit=50",
                repo.host, repo.path
            ),
            token.map(|token| ("Authorization", format!("token {token}"))),
        ),
    };
    let mut request = http_agent(Duration::from_secs(30))
        .get(&url)
        .header("User-Agent", "derisk-agent")
        .header("Accept", "application/json");
    if let Some((name, value)) = &auth {
        request = request.header(*name, value);
    }
    let mut response = request
        .call()
        .into_diagnostic()
        .with_context(|| format!("GET {url}"))?;
    let body: serde_json::Value = response.body_mut().read_json().into_diagnostic()?;
    parse_pull_requests(repo.forge, &body)
}

fn parse_pull_requests(forge: Forge, body: &serde_json::Value) -> Result<Vec<PullRequest>> {
    let items = body
        .as_array()
        .with_context(|| format!("the forge answered with {body}"))?;
    let text = |item: &serde_json::Value, path: &[&str]| {
        path.iter()
            .try_fold(item, |value, key| value.get(key))
            .and_then(|value| value.as_str())
            .unwrap_or_default()
            .to_owned()
    };
    Ok(items
        .iter()
        .map(|item| match forge {
            Forge::GitHub | Forge::Forgejo => PullRequest {
                number: item["number"].as_u64().unwrap_or_default(),
                title: text(item, &["title"]),
                author: text(item, &["user", "login"]),
                url: text(item, &["html_url"]),
                draft: item["draft"].as_bool().unwrap_or(false),
                branch: text(item, &["head", "ref"]),
            },
            Forge::GitLab => PullRequest {
                number: item["iid"].as_u64().unwrap_or_default(),
                title: text(item, &["title"]),
                author: text(item, &["author", "username"]),
                url: text(item, &["web_url"]),
                draft: item["draft"].as_bool().unwrap_or(false)
                    || item["work_in_progress"].as_bool().unwrap_or(false),
                branch: text(item, &["source_branch"]),
            },
        })
        .collect())
}

fn token(repo: &ForgeRepo) -> Option<String> {
    let from_env = |names: &[&str]| {
        names
            .iter()
            .find_map(|name| std::env::var(name).ok().filter(|value| !value.is_empty()))
    };
    match repo.forge {
        Forge::GitHub => from_env(&["GITHUB_TOKEN", "GH_TOKEN"]).or_else(|| {
            // The token gh already holds, so a signed-in user needs no setup.
            let output = Command::new("gh")
                .args(["auth", "token", "--hostname", &repo.host])
                .output()
                .ok()?;
            output
                .status
                .success()
                .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
                .filter(|token| !token.is_empty())
        }),
        Forge::GitLab => from_env(&["GITLAB_TOKEN"]),
        Forge::Forgejo => from_env(&["FORGEJO_TOKEN", "GITEA_TOKEN"]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_forge_shape_parses() -> Result<()> {
        let github = serde_json::json!([{
            "number": 7, "title": "Add MCP tab", "draft": true,
            "user": {"login": "dasmatus"}, "html_url": "https://github.com/o/r/pull/7",
            "head": {"ref": "mcp"}
        }]);
        let pulls = parse_pull_requests(Forge::GitHub, &github)?;
        assert_eq!(pulls[0].number, 7);
        assert_eq!(pulls[0].author, "dasmatus");
        assert!(pulls[0].draft);

        let gitlab = serde_json::json!([{
            "iid": 3, "title": "Fix", "author": {"username": "a"},
            "web_url": "https://gitlab.com/g/p/-/merge_requests/3",
            "source_branch": "fix", "work_in_progress": true
        }]);
        let merges = parse_pull_requests(Forge::GitLab, &gitlab)?;
        assert_eq!(merges[0].number, 3);
        assert_eq!(merges[0].branch, "fix");
        assert!(merges[0].draft);

        assert!(
            parse_pull_requests(Forge::GitHub, &serde_json::json!({"message": "Not Found"}))
                .is_err()
        );
        Ok(())
    }
}
