//! The password questions homectl puts to an agent, which nobody here answers.

/// Answers "cancel" to each password question process `pid` is waiting on,
/// in the system's agent directory and the user's own
/// ([`derisk_install::account::ask_socket`]).
#[cfg(unix)]
pub(super) fn cancel_questions(pid: u32) {
    use derisk_install::account;
    let user = derisk_sys::env::var_os("XDG_RUNTIME_DIR")
        .map(|dir| std::path::PathBuf::from(dir).join("systemd/ask-password"));
    let dirs = std::iter::once(std::path::PathBuf::from(account::ASK_PASSWORD_DIR)).chain(user);
    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            if !entry.file_name().as_encoded_bytes().starts_with(b"ask.") {
                continue;
            }
            let Ok(ask) = std::fs::read_to_string(entry.path()) else {
                continue;
            };
            if let Some(socket) = account::ask_socket(&ask, pid) {
                let _ = std::os::unix::net::UnixDatagram::unbound()
                    .and_then(|s| s.send_to(account::ASK_CANCEL, &socket));
            }
        }
    }
}

/// A browser page runs no commands, so nothing ever asks.
#[cfg(not(unix))]
pub(super) fn cancel_questions(_pid: u32) {}
