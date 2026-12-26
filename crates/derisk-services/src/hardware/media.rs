//! Playback keys, sent to a player on the session bus.

use super::{Media, run_argv};

const PREFIX: &str = "org.mpris.MediaPlayer2.";

/// The well-known names in `list_output` that are players.
#[must_use]
pub fn mpris_names(list_output: &str) -> Vec<String> {
    list_output
        .split(|c: char| c == '"' || c.is_whitespace())
        .filter(|name| {
            name.strip_prefix(PREFIX)
                .is_some_and(|rest| !rest.is_empty() && rest != "Player")
        })
        .map(str::to_owned)
        .collect()
}

/// The player to send a key to: the first one listed, which is how
/// `busctl` reports names that are there.
#[must_use]
pub fn pick_player(names: &[String]) -> Option<&str> {
    names.first().map(String::as_str)
}

/// `busctl` arguments that call `method` on `dest`.
#[must_use]
pub fn mpris_call_argv(dest: &str, method: &str) -> Vec<String> {
    [
        "busctl",
        "--user",
        "call",
        dest,
        "/org/mpris/MediaPlayer2",
        "org.mpris.MediaPlayer2.Player",
        method,
    ]
    .map(str::to_owned)
    .to_vec()
}

pub(super) fn apply(media: Media) -> Result<(), String> {
    let listed = run_argv_output(&[
        "busctl",
        "--user",
        "call",
        "org.freedesktop.DBus",
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
        "ListNames",
    ])?;
    let names = mpris_names(&listed);
    let Some(dest) = pick_player(&names) else {
        return Ok(());
    };
    run_argv(&mpris_call_argv(dest, media.method()))
}

fn run_argv_output(argv: &[&str]) -> Result<String, String> {
    let (program, arguments) = argv.split_first().ok_or("empty command")?;
    let output = std::process::Command::new(program)
        .args(arguments)
        .output()
        .map_err(|e| e.to_string())?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_owned())
    }
}
