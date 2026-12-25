//! The session's polkit authentication agent.
//!
//! polkit decides whether a process may do something; when its answer is
//! "only after someone authenticates" (run0, installing an app for every
//! user, enrolling a fingerprint), it asks the agent registered for the
//! caller's session. Without one it simply refuses. `derisk session`
//! registers itself for its logind session on the system bus and shows each
//! request as a dialog over the desktop ([`derisk::polkit`]).
//!
//! The agent never sees whether a password is right. For each attempt it
//! connects to `polkit-agent-helper-1` on `/run/polkit/agent-helper.socket`
//! (socket-activated as root; NixOS no longer installs it setuid), names the
//! user and the request's cookie, and relays what PAM's `polkit-1` stack
//! asks and what the person types. The helper tells polkitd itself when
//! PAM accepts, then says `SUCCESS`; the agent only returns from
//! `BeginAuthentication` after that, which is what polkitd waits for.
//!
//! D-Bus runs on its own thread with a small tokio runtime, so a slow bus
//! never holds up a frame. The dialog lives in the [`Session`], which the
//! thread updates through the compositor's [`Remote`]; what the person does
//! comes back on a channel per request.

mod agent;
mod attempt;
mod users;

use std::{collections::HashMap, sync::Arc};

use derisk::polkit::AuthDialog;
use mcsapi_compositor::Remote;
use tokio::sync::mpsc;
use tracing::{info, warn};
use zbus::Variant;

use crate::host::Session;
use agent::Agent;

/// The object path polkitd calls the agent at.
const OBJECT_PATH: &str = "/org/derisk/PolicyKit1/AuthenticationAgent";

/// What the person did in a request's dialog.
#[derive(Debug)]
pub enum Reply {
    /// Answered PAM's prompt.
    Answer(String),
    /// Chose someone else to authenticate as.
    Identity(usize),
    /// Closed the dialog.
    Cancel,
}

/// A request the [`Session`] shows: the dialog, and where to send what the
/// person does.
pub struct Prompt {
    /// polkit's cookie for it.
    pub cookie: String,
    /// What the dialog shows.
    pub dialog: AuthDialog,
    /// Back to the request's conversation.
    pub replies: mpsc::UnboundedSender<Reply>,
}

/// Registers the agent for logind session `session_id` and serves it on
/// its own thread until the process exits. Failing to register is logged
/// and leaves the desktop without an agent, as before.
pub fn start(session_id: String, user: String, remote: Remote<Session>) {
    let spawned = std::thread::Builder::new()
        .name("polkit-agent".into())
        .spawn(move || {
            let runtime = match tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                Ok(runtime) => runtime,
                Err(e) => {
                    warn!("polkit agent: {e}");
                    return;
                }
            };
            runtime.block_on(async move {
                match serve(&session_id, user, remote).await {
                    // Calls arrive on the connection's own tasks, which run
                    // while this waits.
                    Ok(_connection) => std::future::pending::<()>().await,
                    Err(e) => warn!("polkit agent not registered: {e}"),
                }
            });
        });
    if let Err(e) = spawned {
        warn!("polkit agent: {e}");
    }
}

async fn serve(
    session_id: &str,
    user: String,
    remote: Remote<Session>,
) -> zbus::Result<zbus::Connection> {
    let agent = Agent {
        remote,
        user,
        running: Arc::default(),
    };
    let connection = zbus::connection::Builder::system()
        .serve_at(OBJECT_PATH, agent)
        .build()
        .await?;
    let authority = zbus::Proxy::new(
        &connection,
        "org.freedesktop.PolicyKit1",
        "/org/freedesktop/PolicyKit1/Authority",
        "org.freedesktop.PolicyKit1.Authority",
    )
    .await?;
    let subject = (
        "unix-session",
        HashMap::from([("session-id", Variant::from(session_id))]),
    );
    // polkitd passes the locale to the action's messages.
    let locale = std::env::var("LC_MESSAGES")
        .or_else(|_| std::env::var("LANG"))
        .unwrap_or_else(|_| "C".to_owned());
    authority
        .call_method(
            "RegisterAuthenticationAgent",
            &(subject, locale.as_str(), OBJECT_PATH),
        )
        .await?;
    info!("polkit agent registered for session {session_id}");
    Ok(connection)
}
