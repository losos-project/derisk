//! How the Backups page puts things: when a run was, what it did, how often
//! they go and what a job is called.

use derisk_nearest::Nearest;
use serde_json::Value;

use super::Run;

/// How long ago `then` was, from `now`, in words.
#[must_use]
pub fn ago(now: u64, then: u64) -> String {
    let secs = now.saturating_sub(then);
    let (n, unit) = match secs {
        0..60 => return "just now".into(),
        60..3600 => (secs / 60, "minute"),
        3600..86_400 => (secs / 3600, "hour"),
        _ => (secs / 86_400, "day"),
    };
    format!("{n} {unit}{} ago", if n == 1 { "" } else { "s" })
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
        format!("{bytes} bytes")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

/// What the last run did, in one line.
#[must_use]
pub fn summary(run: &Run) -> String {
    let mut parts = Vec::new();
    if run.uploaded > 0 {
        parts.push(format!(
            "{} file{} sent ({})",
            run.uploaded,
            if run.uploaded == 1 { "" } else { "s" },
            size(run.bytes)
        ));
    }
    if run.unchanged > 0 {
        parts.push(format!("{} unchanged", run.unchanged));
    }
    if run.deleted > 0 {
        parts.push(format!("{} removed", run.deleted));
    }
    if run.repos > 0 {
        parts.push(format!(
            "{} repositor{}",
            run.repos,
            if run.repos == 1 { "y" } else { "ies" }
        ));
    }
    if run.configs > 0 {
        parts.push(format!(
            "{} config file{} {}",
            run.configs,
            if run.configs == 1 { "" } else { "s" },
            if run.configs_changed {
                "committed"
            } else {
                "unchanged"
            }
        ));
    }
    if parts.is_empty() {
        "Nothing to send.".into()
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
        (Some(c), Some(g)) if c == g => format!("Signed in to LosOS cloud and LosOS Git as {c}."),
        (Some(c), Some(g)) => {
            format!("Signed in to LosOS cloud as {c} and to LosOS Git as {g}.")
        }
        (Some(c), None) => format!("Signed in to LosOS cloud as {c}."),
        (None, Some(g)) => format!("Signed in to LosOS Git as {g}."),
        (None, None) => "Signed in.".to_owned(),
    };
    if v.get("gitOff").and_then(Value::as_bool) == Some(true) {
        line.push_str(" This box has no LosOS Git, so repositories go to LosOS cloud as files.");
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
        "sign-in box" => "Waiting for LosOS Login",
        "sign-in cloud" => "Signing in to LosOS cloud",
        "sign-out" => "Signing out",
        "now" => "Starting a backup",
        "on" => "Turning backups on",
        "off" => "Turning backups off",
        "every" => "Changing how often backups run",
        _ => "Choosing the box",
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
        1 => "every hour".to_owned(),
        24 => "every day".to_owned(),
        168 => "every week".to_owned(),
        h if h % 24 == 0 => format!("every {} days", h / 24),
        h => format!("every {h} hours"),
    }
}
