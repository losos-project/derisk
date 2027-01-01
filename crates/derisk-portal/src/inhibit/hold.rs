//! What an app asks for, and what holds it.

use derisk_words::t;
use std::collections::HashMap;

use ashpd::zbus::{
    self, Connection, OwnedVariant, fdo, interface, message::Header, wire::OwnedFd,
    wire::OwnedObjectPath,
};
use tracing::warn;

use super::{Inhibit, SCREEN_SAVER, SCREEN_SAVER_PATH};
use crate::frontend::Frontend;

/// The portal's flags.
#[derive(Clone, Copy)]
#[repr(u32)]
enum Flag {
    Suspend = 4,
    Idle = 8,
}

/// What an app asks for.
pub(super) struct Wish {
    app: String,
    reason: String,
    flags: u32,
}

impl Wish {
    pub(super) fn new(app: String, flags: u32, options: &HashMap<String, OwnedVariant>) -> Self {
        let reason = options
            .get("reason")
            .and_then(|reason| <&str>::try_from(reason).ok())
            .unwrap_or_default();
        Self {
            app: if app.is_empty() {
                t!("An app").into()
            } else {
                app
            },
            reason: reason.to_owned(),
            flags,
        }
    }

    fn wants(&self, flag: Flag) -> bool {
        self.flags & flag as u32 != 0
    }

    /// Holds it, on the session's bus and on logind's: as much of it as can
    /// be, for the frontend tells the app nothing of a failure. An error when
    /// that is nothing.
    pub(super) async fn hold(
        &self,
        session: &Connection,
        system: Option<&Connection>,
    ) -> zbus::Result<Hold> {
        let mut hold = Hold::default();
        let mut failed = None;
        if self.wants(Flag::Suspend) {
            match self.stay_awake(system).await {
                Ok(lock) => hold.sleep = Some(lock),
                Err(e) => failed = Some(e),
            }
        }
        if self.wants(Flag::Idle) {
            match self.stay_on(session).await {
                Ok(cookie) => hold.screen = Some(cookie),
                Err(e) => failed = Some(e),
            }
        }
        let Some(e) = failed else { return Ok(hold) };
        if hold.screen.is_none() && hold.sleep.is_none() {
            return Err(e);
        }
        warn!(app = self.app, "held only in part: {e}");
        Ok(hold)
    }

    async fn stay_on(&self, session: &Connection) -> zbus::Result<u32> {
        session
            .call_method(
                Some(SCREEN_SAVER),
                SCREEN_SAVER_PATH,
                Some(SCREEN_SAVER),
                "Inhibit",
                &(&self.app, &self.reason),
            )
            .await?
            .body()
            .deserialize()
    }

    /// A weak lock: the session asks for it before it suspends for want of
    /// use, and the person can still suspend.
    async fn stay_awake(&self, system: Option<&Connection>) -> zbus::Result<OwnedFd> {
        let system = system.ok_or_else(|| zbus::Error::Failure("no system bus".into()))?;
        system
            .call_method(
                Some("org.freedesktop.login1"),
                "/org/freedesktop/login1",
                Some("org.freedesktop.login1.Manager"),
                "Inhibit",
                &("sleep", &self.app, &self.reason, "block-weak"),
            )
            .await?
            .body()
            .deserialize()
    }
}

/// What a request holds.
#[derive(Default)]
pub(super) struct Hold {
    /// The session's number for it.
    screen: Option<u32>,
    /// logind's lock, which lasts until this is closed.
    sleep: Option<OwnedFd>,
}

impl Hold {
    pub(super) async fn release(self, session: &Connection) {
        drop(self.sleep);
        let Some(cookie) = self.screen else { return };
        let released = session
            .call_method(
                Some(SCREEN_SAVER),
                SCREEN_SAVER_PATH,
                Some(SCREEN_SAVER),
                "UnInhibit",
                &(cookie,),
            )
            .await;
        if let Err(e) = released {
            warn!("inhibit: {e}");
        }
    }
}

/// `org.freedesktop.impl.portal.Request`, which the app closes when it no
/// longer needs what it asked for.
pub(super) struct Request {
    portal: Inhibit,
    path: OwnedObjectPath,
}

impl Request {
    pub(super) fn new(portal: Inhibit, path: OwnedObjectPath) -> Self {
        Self { portal, path }
    }
}

#[interface(name = "org.freedesktop.impl.portal.Request", crate = "ashpd::zbus")]
impl Request {
    async fn close(&self, #[zbus(header)] header: Header<'_>) -> fdo::Result<()> {
        Frontend::authorize(&self.portal.session, &header).await?;
        self.portal.close(&self.path).await;
        Ok(())
    }
}
