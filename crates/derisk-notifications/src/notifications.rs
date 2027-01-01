//! The session's notification server.
//!
//! Apps show notifications by calling `org.freedesktop.Notifications` on
//! the session bus (the freedesktop Desktop Notifications spec, 1.2):
//! libnotify, GLib's `GNotification` outside a portal, Qt's and Electron's
//! notifications, `notify-send`, and Danube's downloads, which it shows as
//! one persistent notification each with a progress bar and a Cancel
//! button, updated in place. Without a server those calls fail and the app
//! shows nothing. `derisk session --execute` owns the name and draws each
//! notification as a card over the desktop ([`derisk_shell::notification_stack`]
//! holds them, `host::cards` draws them).
//!
//! It never takes the name from a server already running (a mako or dunst
//! the person started): it logs that and leaves notifications to it.
//!
//! As with the polkit agent (`derisk_polkit`), D-Bus runs on its own
//! thread with a small tokio runtime, so a slow bus never holds up a frame.
//! The notifications themselves live with the [`Session`], in a [`Center`],
//! which the thread reaches through the compositor's [`Remote`]; what the
//! person does to a card, and what expires, comes back on a channel, and
//! this thread sends it out as `ActionInvoked` and `NotificationClosed`.
//!
//! A card whose time ran out is only off the screen: the palette lists it in
//! its "Notification centre" until the person opens or dismisses it there
//! ([`derisk_shell::notification_stack::centre`]).

mod center;
mod hint;
mod listing;
mod relay;
mod sender;
mod server;
#[cfg(test)]
mod test_bus;
#[cfg(test)]
mod tests;

use std::sync::Arc;

use mcsapi_compositor::Remote;
use tokio::sync::mpsc;
use tracing::{info, warn};
use zbus::{
    connection::Builder,
    fdo::{RequestNameFlags, RequestNameReply},
};

pub use center::Center;
use center::Event;
use relay::relay;
use server::{Job, Run, Server};

/// The name a notification server owns.
/// A session whose notifications the server fills.
pub trait Notified: 'static {
    /// The notifications, for the server's thread to run its calls on.
    fn notifications_mut(&mut self) -> &mut Center;
}

const NAME: &str = "org.freedesktop.Notifications";

/// Where the spec says clients find it.
const PATH: &str = "/org/freedesktop/Notifications";

/// Serves the spec at [`PATH`] on the bus `builder` connects to and asks
/// for [`NAME`], without taking it from an owner already there. `None`
/// when there is one; otherwise the connection, which must be kept for as
/// long as the server runs, and the center's events, which [`relay`] sends
/// out.
async fn serve(
    builder: Builder<'static>,
    run: Run,
) -> zbus::Result<Option<(zbus::Connection, mpsc::UnboundedReceiver<Event>)>> {
    let (events, received) = mpsc::unbounded_channel();
    // The center learns where its events go before any call can reach it:
    // jobs run in order, and no client finds the server before it has the
    // name.
    if !run(Box::new(move |center: &mut Center| {
        center.events = Some(events);
    })) {
        return Ok(None);
    }
    let connection = builder.serve_at(PATH, Server::new(run)).build().await?;
    // Neither queued for the name nor taking it: another server keeps its
    // notifications, and nobody waits on a queue that never moves.
    let taken = || {
        warn!("another notification server owns {NAME}; derisk does not show notifications");
        Ok(None)
    };
    match connection
        .request_name_with_flags(NAME, RequestNameFlags::DO_NOT_QUEUE)
        .await
    {
        Ok(RequestNameReply::PrimaryOwner | RequestNameReply::AlreadyOwner) => {
            info!("notification server on the session bus");
            Ok(Some((connection, received)))
        }
        // zbus reports the bus's "exists" as an error of its own.
        Ok(RequestNameReply::Exists | RequestNameReply::InQueue) | Err(zbus::Error::NameTaken) => {
            taken()
        }
        Err(e) => Err(e),
    }
}

/// Serves notifications on the session bus on a thread of its own until
/// the process exits. Failing to connect, or finding another server, is
/// logged and leaves the desktop without notifications, as before.
pub fn start<S: Notified>(remote: Remote<S>) {
    let run: Run = Arc::new(move |job: Job| {
        remote.run(move |session: &mut S| job(session.notifications_mut()))
    });
    let spawned = std::thread::Builder::new()
        .name("notifications".into())
        .spawn(move || {
            let runtime = match tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                Ok(runtime) => runtime,
                Err(e) => {
                    warn!("notifications: {e}");
                    return;
                }
            };
            runtime.block_on(async move {
                let served = serve(Builder::session(), run.clone()).await;
                match served {
                    // Calls arrive on the connection's own tasks, which run
                    // while this relays the session's events.
                    Ok(Some((connection, events))) => {
                        if let Err(e) = relay(&connection, events, &run).await {
                            warn!("notifications: {e}");
                        }
                    }
                    Ok(None) => {}
                    Err(e) => warn!("notification server not started: {e}"),
                }
            });
        });
    if let Err(e) = spawned {
        warn!("notifications: {e}");
    }
}
