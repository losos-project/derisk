//! The open requests and sessions, and how they end.

use std::collections::HashMap;
use std::sync::{MutexGuard, PoisonError};

use ashpd::zbus::wire::OwnedObjectPath;
use tracing::warn;

use super::{Hold, Inhibit, Request, Session};

impl Inhibit {
    /// Lets go of what the request at `path` holds.
    pub(super) async fn close(&self, path: &OwnedObjectPath) {
        let hold = self.requests().remove(path);
        if let Some(Some(hold)) = hold {
            hold.release(&self.session).await;
        }
        let server = self.session.object_server();
        let gone = server.remove::<Request, _>(path).await;
        if let Err(e) = gone {
            warn!("inhibit: {e}");
        }
    }

    /// Ends the app's watch at `path`.
    pub(super) async fn forget(&self, path: &OwnedObjectPath) {
        self.watching().retain(|session| session != path);
        let server = self.session.object_server();
        let gone = server.remove::<Session, _>(path).await;
        if let Err(e) = gone {
            warn!("inhibit: {e}");
        }
    }

    pub(super) async fn close_all(&self) {
        let requests: Vec<_> = self.requests().keys().cloned().collect();
        for path in requests {
            self.close(&path).await;
        }
        let sessions = self.watching().clone();
        for path in sessions {
            self.forget(&path).await;
        }
    }

    pub(super) fn requests(&self) -> MutexGuard<'_, HashMap<OwnedObjectPath, Option<Hold>>> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn watching(&self) -> MutexGuard<'_, Vec<OwnedObjectPath>> {
        self.monitors.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
