//! The Power page's power mode: power-profiles-daemon's profile, which
//! sets the CPU's and the platform's energy preference for the whole
//! machine.
//!
//! It is the daemon's setting, not derisk's, so it applies at once rather
//! than on Save, and it is read and set through `powerprofilesctl`, on a
//! worker thread since that is a Python program that takes a moment to
//! start. power-profiles-daemon's polkit policy lets the person at the seat
//! switch it without a password.

use derisk_words::t;
use std::process::{Command, Stdio};

use crate::admin::Program;

/// The profiles power-profiles-daemon offers, in its order, and the active
/// one.
pub type Profiles = (Vec<String>, Option<String>);

/// The profiles `powerprofilesctl list` offers, in its order, and the one
/// it marks active with `*`.
pub fn parse_list(output: &str) -> Profiles {
    let mut profiles = Vec::new();
    let mut active = None;
    for line in output.lines() {
        // A profile's line is its name and a colon, indented two columns,
        // the first of which is `*` for the active one; its details are
        // indented further.
        let (mark, rest) = line.split_at_checked(2).unwrap_or(("", ""));
        let Some(name) = rest.strip_suffix(':') else {
            continue;
        };
        if name.is_empty() || name.starts_with(char::is_whitespace) {
            continue;
        }
        if mark.starts_with('*') {
            active = Some(name.to_owned());
        }
        profiles.push(name.to_owned());
    }
    (profiles, active)
}

/// What a profile is called on the page.
#[must_use]
pub fn label(profile: &str) -> &str {
    match profile {
        "power-saver" => t!("Power saver"),
        "balanced" => t!("Balanced"),
        "performance" => t!("Performance"),
        other => other,
    }
}

/// The command that switches to `profile`.
#[must_use]
pub fn set_argv(profile: &str) -> [&str; 3] {
    ["powerprofilesctl", "set", profile]
}

/// What power-profiles-daemon offers now, or `None` without it. It runs
/// `powerprofilesctl`, so it blocks: call it off the UI thread.
#[must_use]
pub fn read() -> Option<Profiles> {
    let out = Command::new("powerprofilesctl")
        .arg("list")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    Some(parse_list(&String::from_utf8_lossy(&out.stdout)))
}

/// Switches the whole machine to `profile`, or says why it could not;
/// blocks like [`read`].
///
/// # Errors
/// When `powerprofilesctl` cannot be run or refuses.
pub fn set(profile: &str) -> Result<(), String> {
    Program::stdout(&set_argv(profile)).map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_switch_that_fails_says_so() {
        // Refused by powerprofilesctl, or by there being none.
        let error = set("no-such-mode").unwrap_err();
        assert_ne!(error, "");
    }
}
