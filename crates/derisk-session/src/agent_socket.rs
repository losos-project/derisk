//! The agent socket, and the connections on it and on the one for apps
//! ([`super::app_socket`]).

use std::{
    io::{BufReader, Write as _},
    os::unix::net::UnixStream,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
        mpsc,
    },
};

use derisk_ipc::ipc::{self, App, AppRequest, LiveRequest, Request};
use derisk_shell::indicators::Teller;
use mcsapi_compositor::Remote;

use super::{Result, agent_line::respond, app_socket::AppSocket, session::Session};

mod private;

pub(super) use private::PrivateSocket;

/// Binds the agent socket and serves each connection on its own thread,
/// running requests on the live shell through `remote`. The one for apps comes
/// with it, unless `path` is not where programs look for it.
pub(super) fn agent_socket(
    path: Option<PathBuf>,
    remote: Remote<Session>,
) -> Result<Option<PathBuf>> {
    if path.is_none() {
        AppSocket::open(remote.clone())?;
    }
    let Some(path) = path.or_else(|| {
        std::env::var_os("XDG_RUNTIME_DIR")
            .map(|dir| PathBuf::from(dir).join("derisk").join("agent.sock"))
    }) else {
        return Ok(None);
    };
    let listener = PrivateSocket::bind(&path)?;
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let remote = remote.clone();
            std::thread::spawn(move || serve_agent(stream, &remote, None));
        }
    });
    Ok(Some(path))
}

/// Numbers agent connections, so registered trees and menus know their
/// owner.
pub(super) static CONNECTIONS: AtomicU64 = AtomicU64::new(0);

/// The owner of what the session registers itself, such as its machines'
/// palette rows and overview card. Counting from 0, no connection reaches
/// it, so no program can replace them or hear what is picked in them.
pub(super) const SHELL: u64 = u64::MAX;

/// Answers the requests on `stream`, which is `app`'s if it is named.
pub(super) fn serve_agent(stream: UnixStream, remote: &Remote<Session>, app: Option<&App>) {
    let Ok(writer) = stream.try_clone() else {
        return;
    };
    let conn = CONNECTIONS.fetch_add(1, Ordering::Relaxed);
    let writer = Arc::new(Mutex::new(writer));
    // Events for trees and menus this connection registered arrive between
    // responses.
    let (events, event_lines) = mpsc::channel::<String>();
    {
        let writer = writer.clone();
        std::thread::spawn(move || {
            for line in event_lines {
                let Ok(mut w) = writer.lock() else { return };
                if writeln!(w, "{line}").is_err() {
                    return;
                }
            }
        });
    }
    let mut reader = BufReader::new(stream);
    // The portal asks every other second which windows there are: that, and
    // a connection that did nothing else, must not draw the screen again.
    let mut only_looked = true;
    while let Ok(Some(line)) = ipc::read_request(&mut reader) {
        if line.trim().is_empty() {
            continue;
        }
        let (reply, response) = mpsc::channel();
        let events = events.clone();
        let app = app.cloned();
        let looks = Request::only_looks(&line);
        let waits = LiveRequest::waits_for_person(&line);
        only_looked &= looks;
        let answer = move |session: &mut Session| {
            // A locked desktop answers nothing: no window titles, no
            // launches, no actions. A question waits until it is unlocked.
            if session.lock.is_locked() && !waits {
                let _ = reply.send(
                    serde_json::json!({"ok": false, "error": "the session is locked"}).to_string(),
                );
                return;
            }
            let asked = app.map(|app| app.request(&session.shell, &line));
            match asked {
                None => session.agent_line(conn, &line, reply, &events),
                Some(Ok(AppRequest::Passed(line))) => {
                    session.agent_line(conn, &line, reply, &events);
                }
                Some(Ok(AppRequest::Answered(answer))) => respond(&reply, Ok(answer)),
                Some(Err(error)) => respond(&reply, Err(error)),
            }
        };
        let queued = if looks {
            remote.look(answer)
        } else {
            remote.run(answer)
        };
        if !queued {
            return;
        }
        let Ok(response) = response.recv() else {
            break;
        };
        let Ok(mut w) = writer.lock() else { break };
        if writeln!(w, "{response}").is_err() {
            break;
        }
    }
    let leave = move |session: &mut Session| session.agent_disconnected(conn);
    if only_looked {
        remote.look(leave);
    } else {
        remote.run(leave);
    }
}

impl Session {
    /// An agent connection closed: its registered trees and menus go with
    /// it, so a closed program's tab list does not linger in the palette.
    fn agent_disconnected(&mut self, conn: u64) {
        self.registered.retain(|_, (owner, _)| *owner != conn);
        self.shell.menus.disown(conn);
        self.shell.widgets.disown(conn);
        self.redraw |= self.shell.indicators.disown(&Teller::Connection(conn));
        self.shell.palette_sources.disown(conn);
        self.enhanced_assistance_disconnected(conn);
        self.asker_gone(conn);
    }
}
