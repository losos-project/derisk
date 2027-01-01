//! The notification spec's interface on the bus.

use derisk_words::t;
use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, Mutex, PoisonError},
    time::Instant,
};

use derisk_shell::notification_stack::{Hint, Hints, Incoming};
use tokio::sync::oneshot;
use zbus::{
    Connection, OwnedVariant, fdo, interface, message::Header, object_server::SignalEmitter,
};

use super::{center::Center, hint::hint, sender::Sender};

/// Work for the [`Center`], run where it lives.
pub(super) type Job = Box<dyn FnOnce(&mut Center) + Send>;

/// Hands a [`Job`] to the center; `false` once the session has ended. In
/// the session this goes through the compositor's [`Remote`]; tests run
/// the job on a center of their own.
///
/// [`Remote`]: mcsapi_compositor::Remote
pub(super) type Run = Arc<dyn Fn(Job) -> bool + Send + Sync>;

/// The notification server, and what it tells apps that ask about it.
pub(super) struct Server {
    run: Run,
    /// The names on the bus of the programs that sent something.
    known: Mutex<HashSet<String>>,
    capabilities: [&'static str; 3],
    name: &'static str,
    version: &'static str,
}

impl Server {
    /// A server whose center `run` reaches.
    pub(super) fn new(run: Run) -> Self {
        Self {
            run,
            known: Mutex::default(),
            // `actions`: the buttons and the card's default action. `body`: the
            // body is shown, as plain text; `body-markup` is not offered, so
            // apps send none. `persistence`: a notification that never expires
            // stays on screen until the person or the app closes it, and others
            // stay in the palette's "Notification centre" until then. No icons
            // are drawn, so no `icon-static`, and there is no sound.
            capabilities: ["actions", "body", "persistence"],
            name: "derisk",
            version: env!("CARGO_PKG_VERSION"),
        }
    }

    /// Tells the center that the program called `name` left the bus, if it
    /// ever sent anything: every job has the session draw the screen again,
    /// and programs come and go all the time.
    pub(super) fn left(&self, name: String) {
        let mut known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        if known.remove(&name) {
            (self.run)(Box::new(move |center: &mut Center| center.left(&name)));
        }
    }

    /// Runs `job` on the center and waits for what it returns, `None` when
    /// the session has ended.
    async fn ask<T: Send + 'static>(
        &self,
        job: impl FnOnce(&mut Center) -> T + Send + 'static,
    ) -> Option<T> {
        let (answer, answered) = oneshot::channel();
        let queued = (self.run)(Box::new(move |center: &mut Center| {
            let _ = answer.send(job(center));
        }));
        if !queued {
            return None;
        }
        answered.await.ok()
    }
}

fn ended() -> fdo::Error {
    fdo::Error::Failed(t!("the session has ended").into())
}

#[interface(name = "org.freedesktop.Notifications")]
impl Server {
    /// Shows a notification, or updates `replaces_id` in place when it is
    /// the caller's ([`Sender`]), and returns its id.
    // The spec's signature, argument for argument.
    #[allow(clippy::too_many_arguments)]
    async fn notify(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
        app_name: String,
        replaces_id: u32,
        app_icon: String,
        summary: String,
        body: String,
        actions: Vec<String>,
        hints: HashMap<String, OwnedVariant>,
        expire_timeout: i32,
    ) -> fdo::Result<u32> {
        let hints: Vec<(&str, Hint)> = hints.iter().map(|(k, v)| (k.as_str(), hint(v))).collect();
        let incoming = Incoming {
            app_name,
            replaces_id,
            app_icon,
            summary,
            body,
            actions,
            hints: Hints::parse(hints.iter().map(|(k, v)| (*k, v))),
            expire_timeout,
        };
        let sender = Sender::of(connection, &header).await;
        let name = header.sender().map(ToString::to_string);
        if let Some(name) = name.clone() {
            let mut known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
            known.insert(name);
        }
        self.ask(move |center| {
            let id = center.notify_from(sender, incoming, Instant::now());
            if let Some(name) = name {
                center.heard_by(id, name);
            }
            id
        })
        .await
        .ok_or_else(ended)
    }

    /// Closes `id` and sends `NotificationClosed` with reason 3. The spec
    /// asks for an error when `id` is gone; GNOME Shell and most servers
    /// send none, and apps closing a notification the person already
    /// dismissed should not get one, so neither does this. Another app's
    /// notification stays.
    async fn close_notification(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
        id: u32,
    ) -> fdo::Result<()> {
        let sender = Sender::of(connection, &header).await;
        self.ask(move |center| center.close_from(&sender, id))
            .await
            .ok_or_else(ended)
    }

    /// What of the spec this server does.
    fn get_capabilities(&self) -> Vec<String> {
        self.capabilities.map(str::to_owned).to_vec()
    }

    #[zbus(out_args("name", "vendor", "version", "spec_version"))]
    fn get_server_information(&self) -> (String, String, String, String) {
        (
            self.name.to_owned(),
            self.name.to_owned(),
            self.version.to_owned(),
            "1.2".to_owned(),
        )
    }

    /// The person invoked `action_key` of notification `id`.
    #[zbus(signal)]
    pub(super) async fn action_invoked(
        emitter: &SignalEmitter<'_>,
        id: u32,
        action_key: &str,
    ) -> zbus::Result<()>;

    /// Notification `id` closed: 1 expired without being kept, 2 dismissed by
    /// the person, 3 closed by `CloseNotification`.
    #[zbus(signal)]
    pub(super) async fn notification_closed(
        emitter: &SignalEmitter<'_>,
        id: u32,
        reason: u32,
    ) -> zbus::Result<()>;
}
