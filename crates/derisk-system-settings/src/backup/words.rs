//! How the Backups page puts things: when a run was, what it did, how often
//! they go and what a job is called.

use derisk_nearest::Nearest;
use derisk_words::t;
use serde_json::Value;

use super::Run;

/// How long ago `then` was, from `now`, in words.
#[must_use]
pub fn ago(now: u64, then: u64) -> String {
    let secs = now.saturating_sub(then);
    let (minutes, hours, days) = (secs / 60, secs / 3600, secs / 86_400);
    match (days, hours, minutes) {
        (0, 0, 0) => t!("just now").into(),
        (0, 0, 1) => t!("1 minute ago").into(),
        (0, 0, _) => t!("%{minutes} minutes ago", minutes),
        (0, 1, _) => t!("1 hour ago").into(),
        (0, _, _) => t!("%{hours} hours ago", hours),
        (1, _, _) => t!("1 day ago").into(),
        _ => t!("%{days} days ago", days),
    }
}

/// `bytes` in the largest unit that keeps a number above one.
#[must_use]
pub fn size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["bytes", "KB", "MB", "GB", "TB"];
    let mut value: f64 = bytes.nearest();
    let mut unit = 0;
    while value >= 1000.0 && unit + 1 < UNITS.len() {
        value /= 1000.0;
        unit += 1;
    }
    if unit == 0 {
        t!("%{bytes} bytes", bytes)
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

/// What the last run did, in one line.
#[must_use]
pub fn summary(run: &Run) -> String {
    let mut parts = Vec::new();
    if run.uploaded > 0 {
        let size = size(run.bytes);
        parts.push(match run.uploaded {
            1 => t!("1 file sent (%{size})", size),
            count => t!("%{count} files sent (%{size})", count, size),
        });
    }
    if run.unchanged > 0 {
        parts.push(t!("%{count} unchanged", count = run.unchanged));
    }
    if run.deleted > 0 {
        parts.push(t!("%{count} removed", count = run.deleted));
    }
    if run.repos > 0 {
        parts.push(match run.repos {
            1 => t!("1 repository").to_owned(),
            count => t!("%{count} repositories", count),
        });
    }
    if run.configs > 0 {
        parts.push(match (run.configs, run.configs_changed) {
            (1, true) => t!("1 config file committed").to_owned(),
            (1, false) => t!("1 config file unchanged").to_owned(),
            (count, true) => t!("%{count} config files committed", count),
            (count, false) => t!("%{count} config files unchanged", count),
        });
    }
    if parts.is_empty() {
        t!("Nothing to send.").into()
    } else {
        let mut line = parts.join(", ");
        line.push('.');
        line
    }
}

/// What `sign-in box` signed in to, from the line it prints last.
pub fn signed_in_message(out: &str) -> String {
    let v: Value = serde_json::from_str(out.trim()).unwrap_or_default();
    let name = |app: &str| v.get(app).and_then(Value::as_str).map(str::to_owned);
    let mut line = match (name("cloud"), name("git")) {
        (Some(c), Some(g)) if c == g => t!(
            "Signed in to LosOS cloud and LosOS Git as %{name}.",
            name = c
        ),
        (Some(c), Some(g)) => {
            t!(
                "Signed in to LosOS cloud as %{cloud} and to LosOS Git as %{git}.",
                cloud = c,
                git = g
            )
        }
        (Some(c), None) => t!("Signed in to LosOS cloud as %{name}.", name = c),
        (None, Some(g)) => t!("Signed in to LosOS Git as %{name}.", name = g),
        (None, None) => t!("Signed in.").to_owned(),
    };
    if v.get("gitOff").and_then(Value::as_bool) == Some(true) {
        line.push(' ');
        line.push_str(t!(
            "This box has no LosOS Git, so repositories go to LosOS cloud as files."
        ));
    }
    for problem in v
        .get("problems")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
    {
        line.push(' ');
        line.push_str(problem);
    }
    line
}

pub(super) fn job_label(label: &str) -> &'static str {
    match label {
        "sign-in box" => t!("Waiting for LosOS Login"),
        "sign-in cloud" => t!("Signing in to LosOS cloud"),
        "sign-out" => t!("Signing out"),
        "now" => t!("Starting a backup"),
        "on" => t!("Turning backups on"),
        "off" => t!("Turning backups off"),
        "every" => t!("Changing how often backups run"),
        _ => t!("Choosing the box"),
    }
}

/// The choices of how often backups run, in hours: `losos-backup every`
/// takes any from 1 to a week, and these are the ones worth a row.
/// The intervals offered, in hours.
pub const EVERY: [u64; 5] = [1, 6, 12, 24, 168];

/// How often, in words, for a number of hours between backups.
/// How `hours` between backups reads.
#[must_use]
pub fn every_label(hours: u64) -> String {
    match hours {
        1 => t!("every hour").to_owned(),
        24 => t!("every day").to_owned(),
        168 => t!("every week").to_owned(),
        h if h % 24 == 0 => t!("every %{days} days", days = h / 24),
        hours => t!("every %{hours} hours", hours),
    }
}
