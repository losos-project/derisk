//! The Backups page: backups of the home to a LosOS box on the local
//! network, the project's home server.
//!
//! Git repositories in the home go to the box's LosOS Git, each as a private
//! repository, and so do the configs (`~/.config` and the home's dotfiles),
//! as the history of one private repository of their own. Everything else
//! goes to the person's LosOS cloud. None of
//! it is derisk's own setting: `losos-backup`, which the OS runs from a user
//! timer, keeps its own, and this page runs it. `losos-backup status` says
//! where things stand as JSON, `choose` pins a box's certificate, `sign-in
//! box` signs in to both apps through LosOS Login, printing a link and a
//! code for this page to show while the person approves them in a browser,
//! `sign-in cloud` trades a password (on its standard input, never the
//! command line) for an app password, and `on` and `off` turn the
//! daily backup on and off. "Back up now" starts the user unit
//! `losos-backup-now.service`, so the run goes on after Settings closes.
//! Like the Sign-in page, all of it applies at once.
//!
//! On a PC the backups reach the box through the LosOS boxes machine, the
//! one machine that talks to boxes; the boxes offered are the ones it sees.

mod actions;
mod command;
pub mod state;
mod words;

use serde_json::Value;

pub use command::{Prompt, parse_prompt};
use command::{backup, run, run_sign_in};
use words::job_label;
pub use words::{EVERY, ago, every_label, signed_in_message, size, summary};

/// The last run, as `losos-backup status` reports it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Run {
    /// When it finished, in seconds since the epoch.
    pub finished: u64,
    /// `done`, `failed` or `skipped`.
    pub outcome: String,
    /// Why it failed or was skipped.
    pub message: String,
    /// Files uploaded, and their bytes.
    pub uploaded: u64,
    /// See `uploaded`.
    pub bytes: u64,
    /// Files and folders removed from LosOS cloud.
    pub deleted: u64,
    /// Files already up to date.
    pub unchanged: u64,
    /// Files that could not be backed up.
    pub failed: u64,
    /// The first of those, each with why.
    pub failures: Vec<String>,
    /// Repositories pushed.
    pub repos: u64,
    /// Config files in LosOS Git's configs repository, or 0 when they went
    /// to LosOS cloud.
    pub configs: u64,
    /// Whether the run committed a change to them.
    pub configs_changed: bool,
    /// Repositories that could not be, each with why.
    pub repo_failures: Vec<String>,
}

/// Where the backups stand.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Status {
    /// The box chosen, or empty.
    pub box_name: String,
    /// Its certificate's fingerprint.
    pub fingerprint: String,
    /// Whether backups run by themselves.
    pub enabled: bool,
    /// Hours between them: 24 when `losos-backup` is too old to say.
    pub every_hours: u64,
    /// The LosOS cloud account signed in to.
    pub cloud: Option<String>,
    /// The LosOS Git account signed in to.
    pub git: Option<String>,
    /// Whether a backup is going now.
    pub running: bool,
    /// The last run.
    pub last: Option<Run>,
    /// When the last backup that went through finished, or 0.
    pub last_done: u64,
    /// Whether this computer reaches boxes through a LosOS boxes machine.
    pub routed: bool,
    /// The LosOS boxes machines it has.
    pub machines: Vec<String>,
    /// The boxes it can choose now.
    pub boxes: Vec<String>,
}

/// Reads `losos-backup status`.
pub fn parse_status(json: &str) -> Option<Status> {
    let v: Value = serde_json::from_str(json).ok()?;
    let text = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).unwrap_or("").to_owned();
    let number = |v: &Value, key: &str| v.get(key).and_then(Value::as_u64).unwrap_or(0);
    let list = |v: &Value, key: &str| -> Vec<String> {
        v.get(key)
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|s| s.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default()
    };
    let account = |key: &str| v.get(key).and_then(Value::as_str).map(str::to_owned);
    Some(Status {
        box_name: text(&v, "box"),
        fingerprint: text(&v, "fingerprint"),
        enabled: v.get("enabled").and_then(Value::as_bool) == Some(true),
        every_hours: v.get("every_hours").and_then(Value::as_u64).unwrap_or(24),
        cloud: account("cloud"),
        git: account("git"),
        running: v.get("running").and_then(Value::as_bool) == Some(true),
        last: v.get("last").filter(|l| l.is_object()).map(|l| Run {
            finished: number(l, "finished"),
            outcome: text(l, "outcome"),
            message: text(l, "message"),
            uploaded: number(l, "uploaded"),
            bytes: number(l, "bytes"),
            deleted: number(l, "deleted"),
            unchanged: number(l, "unchanged"),
            failed: number(l, "failed"),
            failures: list(l, "failures"),
            repos: number(l, "repos"),
            configs: number(l, "configs"),
            configs_changed: l.get("configs_changed").and_then(Value::as_bool) == Some(true),
            repo_failures: list(l, "repo_failures"),
        }),
        last_done: number(&v, "last_done"),
        routed: v.get("routed").and_then(Value::as_bool) == Some(true),
        machines: list(&v, "machines"),
        boxes: list(&v, "boxes"),
    })
}
