//! What goes between the center and the programs on the bus.

use tokio::sync::mpsc;
use tracing::warn;
use zbus::{
    Connection, export::ordered_stream::OrderedStreamExt, fdo, object_server::SignalEmitter,
};

use super::{PATH, center::Event, server::Server};

impl Server {
    /// Sends the center's events out as signals, and tells it which programs
    /// left the bus, until the session ends.
    pub(super) async fn relay(
        connection: &Connection,
        mut events: mpsc::UnboundedReceiver<Event>,
    ) -> zbus::Result<()> {
        let server = connection
            .object_server()
            .interface::<_, Self>(PATH)
            .await?;
        let emitter = SignalEmitter::new(connection, PATH)?;
        let bus = fdo::DBusProxy::new(connection).await?;
        let mut owners = bus.receive_name_owner_changed().await?;
        loop {
            let event = tokio::select! {
                event = events.recv() => event,
                changed = owners.next() => {
                    let Some(changed) = changed else { return Ok(()) };
                    let changed = changed.args()?;
                    let name = changed.name().to_string();
                    // Programs have a name of their own, which starts with ":".
                    if changed.new_owner().is_none() && name.starts_with(':') {
                        server.get().await.left(name);
                    }
                    continue;
                }
            };
            let sent = match event {
                Some(Event::ActionInvoked(id, key)) => {
                    Self::action_invoked(&emitter, id, &key).await
                }
                Some(Event::Closed(id, reason)) => {
                    Self::notification_closed(&emitter, id, reason.code()).await
                }
                None => return Ok(()),
            };
            if let Err(e) = sent {
                warn!("notifications: {e}");
            }
        }
    }
}
