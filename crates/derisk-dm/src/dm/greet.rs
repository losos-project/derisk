//! Running a greeter, and serving greetd's protocol to it.

use std::{
    fs,
    io::ErrorKind,
    os::{
        fd::AsFd,
        unix::{
            fs::{PermissionsExt, chown},
            net::{UnixListener, UnixStream},
        },
    },
    time::Duration,
};

use derisk_login::greetd::{self, Request, Response};
use nix::poll::{PollFd, PollFlags, PollTimeout, poll};

use super::{
    Options, Result,
    account::Account,
    ended::Ended,
    round::{Live, Pending},
    runtime_dir::RuntimeDir,
    session::spawn_session,
    switch::answer_switches,
};
use crate::pam::{self, Auth, Conversation, Pam};

/// One greeter, and who it authenticated and the session it asked for, if
/// it got that far. Switch user from one of `sessions` while it is up
/// brings it back to the front ([`answer_switches`]).
pub(super) fn greet(
    options: &Options,
    greeter: &Account,
    vt: u32,
    switch: &UnixListener,
    sessions: &[Live],
) -> Result<Option<Pending>> {
    let runtime = RuntimeDir::new(&options.runtime_dir);
    runtime.create()?;
    let socket = options.runtime_dir.join(format!("greeter-vt{vt}.sock"));
    let listener = RuntimeDir::listen(&socket)?;
    // Only the greeter user may talk to the display manager: it is what can
    // ask for anyone's password to be checked.
    chown(&socket, Some(greeter.uid), Some(greeter.gid))?;
    fs::set_permissions(&socket, fs::Permissions::from_mode(0o600))?;

    let greeter_name = greeter.name.to_string_lossy().into_owned();
    let pam = Pam::start(
        &options.greeter_service,
        &greeter_name,
        Conversation::new(None),
    )?;
    let mut env = vec![format!("GREETD_SOCK={}", socket.display())];
    env.extend(runtime.drawing());
    let worker = spawn_session(pam, greeter, vt, "greeter", &options.greeter, &env, false)?;

    // Wait for the greeter to connect, or to die before it does.
    let stream = loop {
        match listener.accept() {
            Ok((stream, _)) => break Some(stream),
            Err(e) if e.kind() == ErrorKind::WouldBlock => {
                if let Some(ended) = Ended::already(worker) {
                    runtime.ended(ended);
                    break None;
                }
                answer_switches(switch, sessions, vt);
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(e) => return Err(e.into()),
        }
    };
    let _ = fs::remove_file(&socket);
    match stream {
        Some(stream) => {
            stream.set_nonblocking(false)?;
            // Its compositor has the display by now: that is what starts
            // the program that connects.
            runtime.on_screen(worker);
            let pending = serve(options, stream, vt, switch, sessions);
            runtime.ended(Ended::wait(worker));
            Ok(pending)
        }
        // Most likely it cannot start at all; retrying at once would only
        // fill the journal.
        None => Err("the greeter exited before it connected".into()),
    }
}

/// Serves the greeter until it hangs up. Returns the authenticated user and
/// the session they asked for, if the greeter got that far.
fn serve(
    options: &Options,
    mut stream: UnixStream,
    vt: u32,
    switch: &UnixListener,
    sessions: &[Live],
) -> Option<Pending> {
    let mut pending: Option<Pending> = None;
    loop {
        // Wait for the greeter's next request, answering Switch user from
        // the sessions meanwhile.
        if !readable(&stream, switch) {
            answer_switches(switch, sessions, vt);
            continue;
        }
        let Ok(request) = greetd::read_request(&mut stream) else {
            // EOF: the greeter is done (it exits after a start).
            return pending;
        };
        let response = match request {
            Request::CreateSession { username } => {
                if pending.is_some() {
                    error("a session is already being set up")
                } else {
                    match authenticate(options, &mut stream, &username, vt) {
                        Auth::Ok(pam) => {
                            pending = Some(Pending {
                                pam,
                                username,
                                start: None,
                            });
                            Response::Success
                        }
                        Auth::Broken => return None,
                        // A cancel that ended the conversation gets its
                        // answer here, as does a refusal.
                        other => other.response().unwrap_or(Response::Success),
                    }
                }
            }
            Request::StartSession { cmd, env } => match pending.as_mut() {
                Some(p) if !cmd.is_empty() => {
                    p.start = Some((cmd, env));
                    Response::Success
                }
                Some(_) => error("no command to start"),
                None => error("no authenticated session to start"),
            },
            Request::CancelSession => {
                if pending.as_ref().is_some_and(|p| p.start.is_some()) {
                    error("the session is already started")
                } else {
                    pending = None;
                    Response::Success
                }
            }
            Request::PostAuthMessageResponse { .. } => error("no question was asked"),
        };
        if greetd::write_response(&mut stream, &response).is_err() {
            return pending;
        }
    }
}

pub(super) fn error(description: &str) -> Response {
    Response::Error {
        error_type: "error".into(),
        description: description.into(),
    }
}

/// Runs PAM's authentication for `username`, with the greeter answering its
/// prompts over `stream`.
pub(super) fn authenticate(
    options: &Options,
    stream: &mut UnixStream,
    username: &str,
    vt: u32,
) -> Auth {
    let Ok(channel) = stream.try_clone() else {
        return Auth::Broken;
    };
    pam::authenticate(
        &options.service,
        username,
        Some(vt),
        pam::Expired::Change,
        Box::new(channel),
    )
}

/// Whether the greeter's `stream` has something to read (or hung up), as
/// against a Switch user request arriving on `switch` first.
fn readable(stream: &UnixStream, switch: &UnixListener) -> bool {
    let mut fds = [
        PollFd::new(stream.as_fd(), PollFlags::POLLIN),
        PollFd::new(switch.as_fd(), PollFlags::POLLIN),
    ];
    // On an error (EINTR) the read decides: it blocks until the greeter
    // speaks, which is what serving it did before.
    poll(&mut fds, PollTimeout::NONE).is_err() || fds[0].revents() != Some(PollFlags::empty())
}

#[cfg(test)]
mod tests;
