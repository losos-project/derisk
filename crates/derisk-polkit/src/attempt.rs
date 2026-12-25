//! Attempts to authenticate someone, through polkit's helper.

use derisk_login::polkit::{HelperLine, Identity};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::UnixStream,
    sync::mpsc,
};
use tracing::warn;

use super::{
    Asked, Reply,
    agent::{Agent, PolkitError},
};
use derisk_dm::pam;

/// Where polkit's helper listens for agents.
const HELPER_SOCKET: &str = "/run/polkit/agent-helper.socket";

/// How many refused attempts a request gets before the agent gives up and
/// polkit refuses the action, as other agents do.
const ATTEMPTS: usize = 3;

/// How one attempt ended.
enum Attempt {
    Success,
    Refused,
    Switch(usize),
    Cancelled,
}

impl<S: Asked> Agent<S> {
    /// Runs attempts until one succeeds, the person cancels, or
    /// [`ATTEMPTS`] are refused.
    pub(super) async fn authenticate(
        &self,
        cookie: &str,
        identities: &[Identity],
        mut chosen: usize,
        rx: &mut mpsc::UnboundedReceiver<Reply>,
    ) -> Result<(), PolkitError> {
        let mut refused = 0;
        while refused < ATTEMPTS {
            let name = &identities[chosen].name;
            match self.attempt(cookie, name, rx).await {
                Ok(Attempt::Success) => return Ok(()),
                Ok(Attempt::Cancelled) => {
                    return Err(PolkitError::Cancelled("cancelled".into()));
                }
                Ok(Attempt::Switch(index)) if index < identities.len() => {
                    chosen = index;
                    refused = 0;
                }
                Ok(Attempt::Switch(_)) => {}
                Ok(Attempt::Refused) => {
                    refused += 1;
                    let cookie = cookie.to_owned();
                    self.remote
                        .run(move |session: &mut S| session.polkit_failed(&cookie));
                }
                Err(e) => {
                    warn!("polkit's helper: {e}");
                    return Err(PolkitError::Failed(format!("polkit's helper: {e}")));
                }
            }
        }
        Err(PolkitError::Failed("too many failed attempts".into()))
    }

    /// One PAM conversation through the helper, as `user`.
    async fn attempt(
        &self,
        cookie: &str,
        user: &str,
        rx: &mut mpsc::UnboundedReceiver<Reply>,
    ) -> std::io::Result<Attempt> {
        let stream = UnixStream::connect(HELPER_SOCKET).await?;
        let (read, mut write) = stream.into_split();
        // The user, then the cookie, each on a line: the cookie goes over
        // the socket rather than the command line so no one else sees it.
        write
            .write_all(format!("{user}\n{cookie}\n").as_bytes())
            .await?;
        let mut lines = BufReader::new(read).lines();
        loop {
            tokio::select! {
                line = lines.next_line() => {
                    // The helper hung up without a verdict: PAM failed in a
                    // way it did not report, so this attempt counts as
                    // refused rather than ending the request.
                    let Some(line) = line? else {
                        return Ok(Attempt::Refused);
                    };
                    let Some(parsed) = HelperLine::parse(&line) else {
                        warn!("polkit's helper wrote something unknown");
                        return Ok(Attempt::Refused);
                    };
                    match parsed {
                        HelperLine::Success => return Ok(Attempt::Success),
                        HelperLine::Failure => return Ok(Attempt::Refused),
                        _ => {
                            let cookie = cookie.to_owned();
                            self.remote.run(move |session: &mut S| {
                                session.polkit_line(&cookie, &parsed);
                            });
                        }
                    }
                }
                reply = rx.recv() => match reply {
                    Some(Reply::Answer(mut answer)) => {
                        // A newline would end the answer early and start
                        // the next one; PAM never asks for one.
                        answer.retain(|c| c != '\n');
                        answer.push('\n');
                        let sent = write.write_all(answer.as_bytes()).await;
                        pam::wipe(&mut answer);
                        sent?;
                    }
                    // Hanging up ends the helper's PAM conversation.
                    Some(Reply::Identity(index)) => return Ok(Attempt::Switch(index)),
                    Some(Reply::Cancel) | None => return Ok(Attempt::Cancelled),
                }
            }
        }
    }
}
