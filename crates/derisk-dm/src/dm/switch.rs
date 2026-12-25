//! Switch user: the socket sessions ask for the login screen on.

use std::{
    fs,
    os::unix::{
        fs::PermissionsExt,
        net::{UnixListener, UnixStream},
    },
    path::Path,
};

use nix::sys::socket::{getsockopt, sockopt::PeerCredentials};
use tracing::info;

use super::{Result, round::Live, runtime_dir::RuntimeDir, vt::Console};

/// Where a session asks for the login screen, to let someone else log in
/// while it stays running. Anyone can connect; only the session on the
/// screen is listened to ([`switch_requested`]).
pub const SWITCH_SOCKET: &str = derisk_actions::systemd::SWITCH_USER_SOCKET;

/// The socket sessions ask for the login screen on, open to everyone:
/// connecting is the whole request.
pub(super) fn listen_for_switches(runtime_dir: &Path) -> Result<UnixListener> {
    RuntimeDir::new(runtime_dir).create()?;
    let path = runtime_dir.join(Path::new(SWITCH_SOCKET).file_name().unwrap_or_default());
    let listener = RuntimeDir::listen(&path)?;
    fs::set_permissions(&path, fs::Permissions::from_mode(0o666))?;
    Ok(listener)
}

/// Whether someone asked for the login screen since the last look: the
/// owner of one of `sessions` while it is on the screen (`active`). Anyone
/// else's request is dropped, so a program in a session in the background
/// cannot pull the screen away from whoever is using it.
pub(super) fn switch_requested(
    listener: &UnixListener,
    sessions: &[Live],
    active: Option<u32>,
) -> bool {
    let mut asked = false;
    while let Ok((stream, _)) = listener.accept() {
        let Some(uid) = peer_uid(&stream) else {
            continue;
        };
        if sessions
            .iter()
            .any(|s| s.uid == uid && active == Some(s.vt))
        {
            info!("switching user");
            asked = true;
        }
    }
    asked
}

/// Brings the login screen on `vt` back to the front when one of
/// `sessions` asks for it, as [`switch_requested`] judges: its owner went
/// back to it from the login screen without logging in, and now wants the
/// login screen again.
pub(super) fn answer_switches(switch: &UnixListener, sessions: &[Live], vt: u32) {
    if switch_requested(switch, sessions, Console::active()) {
        Console::activate(vt);
    }
}

/// Who connected on `stream`, as the kernel recorded at connect time.
fn peer_uid(stream: &UnixStream) -> Option<libc::uid_t> {
    let credentials = getsockopt(stream, PeerCredentials).ok()?;
    Some(credentials.uid())
}

#[cfg(test)]
mod tests {
    use nix::unistd::geteuid;

    use super::*;

    #[test]
    fn the_peer_is_the_user_who_connected() {
        let (ours, _theirs) = UnixStream::pair().unwrap();
        assert_eq!(peer_uid(&ours), Some(geteuid().as_raw()));
    }
}
