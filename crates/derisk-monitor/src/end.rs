//! Ending a process.

/// Sends SIGTERM to a process with the `kill` command.
///
/// # Errors
///
/// When `kill` cannot be run, or fails: then the error is what it said.
#[cfg(not(target_family = "wasm"))]
pub fn terminate(pid: u32) -> std::io::Result<()> {
    let done = std::process::Command::new("kill")
        .args(["-TERM", &pid.to_string()])
        .output()?;
    if done.status.success() {
        return Ok(());
    }
    // "kill: sending signal to 42 failed: No such process".
    let said = String::from_utf8_lossy(&done.stderr);
    let why = said.trim().rsplit(": ").next().unwrap_or_default();
    Err(std::io::Error::other(if why.is_empty() {
        format!("kill exited with {}", done.status)
    } else {
        why.to_owned()
    }))
}

/// Takes one of the browser demo's made-up processes out of its `/proc`.
///
/// # Errors
///
/// When there is no such process.
#[cfg(target_family = "wasm")]
pub fn terminate(pid: u32) -> std::io::Result<()> {
    derisk_sys::fs::remove_dir_all(format!("/proc/{pid}"))
}
