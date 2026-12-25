//! `org.freedesktop.impl.portal.Inhibit`: apps that ask for the screen to
//! stay on, or for the machine not to sleep.
//!
//! | Asked for | Held by |
//! | --- | --- |
//! | idle | derisk's session, through `org.freedesktop.ScreenSaver` |
//! | suspend | logind's `sleep` lock |
//! | logout, user switch | nothing: only the person does either |
//!
//! ashpd has no trait for this portal, so it goes on the connection beside
//! ashpd's own, and like those answers only the frontend.

mod close;
mod hold;
mod monitor;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use ashpd::zbus::{
    self, Connection, OwnedVariant,
    export::ordered_stream::OrderedStreamExt,
    fdo::{self, DBusProxy},
    interface,
    message::Header,
    object_server::ResponseDispatchNotifier,
    wire::OwnedObjectPath,
};

use hold::{Hold, Request, Wish};
use monitor::Session;

use crate::{
    frontend::{self, Frontend},
    portal::PATH,
};

/// What serves the screen being kept on, and says when it is locked.
const SCREEN_SAVER: &str = "org.freedesktop.ScreenSaver";
const SCREEN_SAVER_PATH: &str = "/org/freedesktop/ScreenSaver";

/// The portal, shared with the objects it exports.
#[derive(Clone)]
pub struct Inhibit {
    /// The session bus, with the frontend and the session's screen saver.
    session: Connection,
    /// The bus logind is on, if there is one.
    system: Option<Connection>,
    /// The open requests, with nothing until theirs is held.
    held: Arc<Mutex<HashMap<OwnedObjectPath, Option<Hold>>>>,
    /// The apps that watch for the screen being locked.
    monitors: Arc<Mutex<Vec<OwnedObjectPath>>>,
}

#[interface(name = "org.freedesktop.impl.portal.Inhibit", crate = "ashpd::zbus")]
impl Inhibit {
    /// Holds what `flags` ask for until the request at `handle` is closed.
    async fn inhibit(
        &self,
        #[zbus(header)] header: Header<'_>,
        handle: OwnedObjectPath,
        app_id: String,
        window: &str,
        flags: u32,
        options: HashMap<String, OwnedVariant>,
    ) -> fdo::Result<()> {
        Frontend::authorize(&self.session, &header).await?;
        tracing::debug!(app_id, window, flags, "asks to keep something on");
        // The request first, for the frontend may close it at any time.
        self.requests().insert(handle.clone(), None);
        let request = Request::new(self.clone(), handle.clone());
        self.session.object_server().at(&handle, request).await?;

        let wish = Wish::new(app_id, flags, &options);
        let hold = wish.hold(&self.session, self.system.as_ref()).await;
        let hold = match hold {
            Ok(hold) => hold,
            Err(e) => {
                self.close(&handle).await;
                return Err(e.into());
            }
        };
        let closed = match self.requests().get_mut(&handle) {
            Some(open) => {
                *open = Some(hold);
                None
            }
            None => Some(hold),
        };
        if let Some(hold) = closed {
            hold.release(&self.session).await;
        }
        Ok(())
    }

    /// Tells the app whether the screen is locked, now and at each change,
    /// until it closes the session.
    async fn create_monitor(
        &self,
        #[zbus(header)] header: Header<'_>,
        handle: OwnedObjectPath,
        session_handle: OwnedObjectPath,
        app_id: &str,
        window: &str,
    ) -> fdo::Result<ResponseDispatchNotifier<u32>> {
        Frontend::authorize(&self.session, &header).await?;
        tracing::debug!(app_id, window, %handle, "watches for the screen being locked");
        let session = Session::new(self.clone(), session_handle.clone());
        self.session
            .object_server()
            .at(&session_handle, session)
            .await?;
        self.watching().push(session_handle.clone());
        // The frontend knows the session only once it has this answer.
        let bus = self.session.clone();
        let tell = async move {
            let locked = Session::locked(&bus).await;
            Session::tell(&bus, &session_handle, locked).await;
        };
        Ok(ResponseDispatchNotifier::followed_by(
            0,
            &self.session,
            tell,
        ))
    }

    /// Answers "the session is ending", which derisk never says.
    fn query_end_response(&self, session_handle: OwnedObjectPath) {
        let watching = self.watching().contains(&session_handle);
        let session = session_handle.into_inner();
        tracing::debug!(%session, watching, "an app is ready for an end that does not come");
    }
}

impl Inhibit {
    /// The portal on the bus `session`, with the bus logind is on.
    #[must_use]
    pub fn new(session: Connection, system: Option<Connection>) -> Self {
        Self {
            session,
            system,
            held: Arc::default(),
            monitors: Arc::default(),
        }
    }

    /// Serves until the bus goes away. A frontend that goes away
    /// takes its requests with it.
    ///
    /// # Errors
    /// When the bus is gone, or has another object at the portal's path.
    pub async fn serve(self) -> zbus::Result<()> {
        let connection = &self.session;
        connection.object_server().at(PATH, self.clone()).await?;
        let mut owners = DBusProxy::new(connection)
            .await?
            .receive_name_owner_changed_with_args(&[(0, frontend::NAME)])
            .await?;
        let saver =
            zbus::Proxy::new(connection, SCREEN_SAVER, SCREEN_SAVER_PATH, SCREEN_SAVER).await?;
        let mut locks = saver.receive_signal("ActiveChanged").await?;
        tokio::spawn(async move {
            loop {
                tokio::select! {
                    Some(changed) = owners.next() => {
                        if changed.args().is_ok_and(|a| a.old_owner().is_some()) {
                            self.close_all().await;
                        }
                    }
                    Some(locked) = locks.next() => {
                        let Ok(locked) = locked.body().deserialize() else { continue };
                        let sessions = self.watching().clone();
                        for session in sessions {
                            Session::tell(&self.session, &session, locked).await;
                        }
                    }
                    else => return,
                }
            }
        });
        Ok(())
    }
}
