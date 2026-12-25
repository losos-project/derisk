//! Apps that ask over D-Bus for the screen to stay on.
//!
//! `org.freedesktop.ScreenSaver` on the session bus: `Inhibit` while a video
//! or a presentation runs, `UnInhibit` after it. Browsers, games and video
//! players call it, and derisk's portal backend does for Flatpak apps. An app
//! that leaves the bus asks for nothing any more.
//!
//! What it does is what a window's idle inhibitor does: the session neither
//! dims, locks nor suspends for want of use, and the top bar says why
//! (`derisk-session`). The person can still lock and suspend, and once they
//! lock no app keeps the screen on.
//!
//! Like `derisk-notifications`, it runs on a thread of its own, leaves the
//! name to a server already running, and reaches any session that is
//! [`KeptAwake`].

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod holds;
mod serve;
// The private bus the notification server is tested on.
#[cfg(test)]
#[path = "../../derisk-notifications/src/notifications/test_bus.rs"]
mod test_bus;
#[cfg(test)]
mod tests;

use std::sync::{Arc, Mutex, PoisonError};

use holds::Holds;
use tokio::sync::watch;
use tracing::info;
use zbus::{
    Connection,
    fdo::{self, DBusProxy},
    interface,
    message::Header,
    object_server::SignalEmitter,
};

/// The name a screen saver owns.
const NAME: &str = "org.freedesktop.ScreenSaver";

/// Where clients look for it: the usual path, and the one Firefox and older
/// apps call.
const PATHS: [&str; 2] = ["/org/freedesktop/ScreenSaver", "/ScreenSaver"];

/// Tells the session whether any app wants the screen on, on each change.
type Report = Arc<dyn Fn(bool) + Send + Sync>;

/// A session that apps keep awake.
pub trait KeptAwake: 'static {
    /// An app asked for the screen to stay on, or the last one that did no
    /// longer does.
    fn apps_keep_awake(&mut self, held: bool);

    /// Tells `apps` from now on when the session is locked or unlocked.
    fn tell_locked_to(&mut self, apps: watch::Sender<bool>);
}

/// The screen saver, as apps see it.
#[derive(Clone)]
pub struct ScreenSaver {
    holds: Arc<Mutex<Holds>>,
    report: Report,
    /// Whether the session is locked.
    locked: watch::Receiver<bool>,
}

#[interface(name = "org.freedesktop.ScreenSaver")]
impl ScreenSaver {
    /// Keeps the screen on until `UnInhibit` is called with the number this
    /// returns, or the caller leaves the bus.
    async fn inhibit(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
        application_name: &str,
        reason_for_inhibit: &str,
    ) -> fdo::Result<u32> {
        let sender = header
            .sender()
            .ok_or_else(|| fdo::Error::AccessDenied("the call names no sender".into()))?;
        let cookie = self
            .change(|holds| holds.add(sender))
            .ok_or_else(|| fdo::Error::LimitsExceeded("too many requests".into()))?;
        info!(
            app = application_name,
            reason = reason_for_inhibit,
            "keeps the screen on"
        );
        // It may have left before its call was read, and then nothing more is
        // heard of it.
        let bus = DBusProxy::new(connection).await?;
        if !bus.name_has_owner(sender.clone().into()).await? {
            self.change(|holds| holds.gone(sender));
        }
        Ok(cookie)
    }

    /// Ends the caller's own request with this number.
    fn un_inhibit(&self, #[zbus(header)] header: Header<'_>, cookie: u32) {
        self.change(move |holds| {
            if let Some(sender) = header.sender() {
                holds.release(cookie, sender);
            }
        });
    }

    /// Whether the session is locked.
    fn get_active(&self) -> bool {
        *self.locked.borrow()
    }

    /// The session was locked or unlocked.
    #[zbus(signal)]
    async fn active_changed(emitter: &SignalEmitter<'_>, new_value: bool) -> zbus::Result<()>;
}

impl ScreenSaver {
    /// Changes what is held, and tells the session if that makes a
    /// difference. Told under the lock, so that it hears of changes in order.
    fn change<T>(&self, change: impl FnOnce(&mut Holds) -> T) -> T {
        let mut holds = self.holds.lock().unwrap_or_else(PoisonError::into_inner);
        let before = holds.any();
        let result = change(&mut holds);
        if holds.any() != before {
            (self.report)(holds.any());
        }
        result
    }
}
