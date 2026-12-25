//! The interface polkitd calls, one dialog for each request.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use derisk_login::polkit::{AuthDialog, Identity, pick};
use mcsapi_compositor::Remote;
use tokio::sync::mpsc;
use tracing::info;
use zbus::{OwnedVariant, interface};

use super::{Asked, Prompt, Reply, users::unix_user};

/// The errors polkitd understands from an agent.
#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "org.freedesktop.PolicyKit1.Error")]
pub(super) enum PolkitError {
    #[zbus(error)]
    ZBus(zbus::Error),
    /// Authentication did not happen.
    Failed(String),
    /// The person, or polkitd, cancelled it.
    Cancelled(String),
}

pub(super) struct Agent<S> {
    pub(super) remote: Remote<S>,
    /// Who is logged in, asked first when polkit accepts them.
    pub(super) user: String,
    /// Each running request's channel, by cookie, so polkitd's
    /// `CancelAuthentication` reaches it.
    pub(super) running: Arc<Mutex<HashMap<String, mpsc::UnboundedSender<Reply>>>>,
}

#[interface(name = "org.freedesktop.PolicyKit1.AuthenticationAgent")]
impl<S: Asked> Agent<S> {
    /// Authenticates someone in `identities` for `cookie`, returning once
    /// polkitd has been told, or with an error when nobody did.
    async fn begin_authentication(
        &self,
        action_id: String,
        message: String,
        icon_name: String,
        details: HashMap<String, String>,
        cookie: String,
        identities: Vec<(String, HashMap<String, OwnedVariant>)>,
    ) -> Result<(), PolkitError> {
        // polkitd sends these too, but the dialog shows neither.
        drop((icon_name, details));
        let identities: Vec<Identity> = identities
            .iter()
            .filter_map(|(kind, details)| unix_user(kind, details))
            .collect();
        if identities.is_empty() {
            return Err(PolkitError::Failed(
                "no user derisk can ask to authenticate".into(),
            ));
        }
        info!(action = %action_id, "polkit asks to authenticate");
        let chosen = pick(&identities, &self.user);
        let (replies, mut rx) = mpsc::unbounded_channel();
        if let Ok(mut running) = self.running.lock() {
            running.insert(cookie.clone(), replies.clone());
        }
        let dialog = AuthDialog::new(&message, &action_id, identities.clone(), chosen);
        let shown = {
            let cookie = cookie.clone();
            self.remote.run(move |session: &mut S| {
                session.polkit_begin(Prompt {
                    cookie,
                    dialog,
                    replies,
                });
            })
        };
        let result = if shown {
            self.authenticate(&cookie, &identities, chosen, &mut rx)
                .await
        } else {
            Err(PolkitError::Failed("the session has ended".into()))
        };
        if let Ok(mut running) = self.running.lock() {
            running.remove(&cookie);
        }
        let ended = cookie.clone();
        self.remote
            .run(move |session: &mut S| session.polkit_end(&ended));
        match &result {
            Ok(()) => info!(action = %action_id, "authenticated"),
            Err(e) => info!(action = %action_id, "not authenticated: {e}"),
        }
        result
    }

    /// polkitd no longer needs `cookie` (the caller went away, or timed
    /// out): the dialog closes.
    fn cancel_authentication(&self, cookie: &str) {
        if let Ok(running) = self.running.lock()
            && let Some(replies) = running.get(cookie)
        {
            let _ = replies.send(Reply::Cancel);
        }
    }
}
