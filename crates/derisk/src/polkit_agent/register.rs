//! Registering the agent with polkitd, and again each time polkitd starts:
//! it keeps its agents in memory, so one that restarted knows of none.

use std::{collections::HashMap, sync::Arc, time::Duration};

use mcsapi_compositor::Remote;
use tracing::{info, warn};
use zbus::{Connection, Proxy, Variant, export::ordered_stream::OrderedStreamExt};

use super::{OBJECT_PATH, agent::Agent};
use crate::host::Session;

/// How long after polkitd refused the agent, or could not be reached, to
/// try again.
const RETRY: Duration = Duration::from_secs(30);

/// Registers the agent for logind session `session_id` and serves it on
/// its own thread until the process exits. Without a system bus that is
/// logged and leaves the desktop without an agent.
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
            let agent = Agent {
                remote,
                user,
                running: Arc::default(),
            };
            if let Err(e) = runtime.block_on(agent.serve(&session_id)) {
                warn!("polkit agent: {e}");
            }
        });
    if let Err(e) = spawned {
        warn!("polkit agent: {e}");
    }
}

impl Agent {
    /// Serves the agent, registered with whichever polkitd runs, until the
    /// bus goes away. polkitd's calls arrive on the connection's own tasks.
    async fn serve(self, session_id: &str) -> zbus::Result<()> {
        let connection = zbus::connection::Builder::system()
            .serve_at(OBJECT_PATH, self)
            .build()
            .await?;
        let authority = Registration::authority(&connection).await?;
        let mut owners = authority.receive_owner_changed().await?;
        Registration::keep(
            async || Registration::make(&authority, session_id).await,
            async || {
                let owner = owners.next().await?;
                Some(owner.map(|name| name.to_string()))
            },
            RETRY,
        )
        .await;
        Ok(())
    }
}

/// The agent's place in polkitd's list.
struct Registration;

impl Registration {
    async fn authority(connection: &Connection) -> zbus::Result<Proxy<'static>> {
        Proxy::new(
            connection,
            "org.freedesktop.PolicyKit1",
            "/org/freedesktop/PolicyKit1/Authority",
            "org.freedesktop.PolicyKit1.Authority",
        )
        .await
    }

    /// Registers the agent for `session_id`, and returns the bus name of
    /// the polkitd that took it.
    async fn make(authority: &Proxy<'_>, session_id: &str) -> zbus::Result<String> {
        let subject = (
            "unix-session",
            HashMap::from([("session-id", Variant::from(session_id))]),
        );
        // polkitd passes the locale to the action's messages.
        let locale = std::env::var("LC_MESSAGES")
            .or_else(|_| std::env::var("LANG"))
            .unwrap_or_else(|_| "C".to_owned());
        let reply = authority
            .call_method(
                "RegisterAuthenticationAgent",
                &(subject, locale.as_str(), OBJECT_PATH),
            )
            .await?;
        info!("polkit agent registered for session {session_id}");
        let header = reply.header();
        Ok(header.sender().map(ToString::to_string).unwrap_or_default())
    }

    /// Registers with `register`, and again when `next_owner` tells of a
    /// polkitd other than the one that took the last registration, or
    /// `retry` after a failure. Returns once `next_owner` has ended.
    async fn keep(
        mut register: impl AsyncFnMut() -> zbus::Result<String>,
        mut next_owner: impl AsyncFnMut() -> Option<Option<String>>,
        retry: Duration,
    ) {
        loop {
            let holder = register()
                .await
                .inspect_err(|e| warn!("polkit agent not registered: {e}"))
                .ok();
            loop {
                tokio::select! {
                    owner = next_owner() => match owner {
                        Some(Some(owner)) if holder.as_ref() != Some(&owner) => break,
                        // polkitd stopped, or is the one just registered
                        // with, which that call may have started.
                        Some(_) => {}
                        None => return,
                    },
                    () = tokio::time::sleep(retry), if holder.is_none() => break,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    #[tokio::test]
    async fn a_polkitd_that_restarted_is_told_of_the_agent_again() {
        let made = Cell::new(0);
        // The first call starts polkitd, which the bus tells of too; then
        // it restarts, and the bus goes away.
        let mut told = [Some(":1.1"), None, Some(":1.2")].into_iter();
        Registration::keep(
            async || {
                made.set(made.get() + 1);
                Ok(format!(":1.{}", made.get()))
            },
            async || told.next().map(|owner| owner.map(str::to_owned)),
            RETRY,
        )
        .await;
        assert_eq!(made.get(), 2);
    }

    #[tokio::test]
    async fn a_registration_that_failed_is_tried_again() {
        let made = Cell::new(0);
        Registration::keep(
            async || {
                made.set(made.get() + 1);
                match made.get() {
                    1 => Err(zbus::Error::InterfaceNotFound),
                    _ => Ok(":1.1".to_owned()),
                }
            },
            async || match made.get() {
                1 => std::future::pending().await,
                _ => None,
            },
            Duration::ZERO,
        )
        .await;
        assert_eq!(made.get(), 2);
    }
}
