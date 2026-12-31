//! The thread the menus are followed on.

use std::sync::Arc;

use mcsapi_compositor::Remote;
use tokio::sync::mpsc;
use tracing::warn;
use zbus::connection::Builder;

use crate::{Menued, Order, serve::Server};

/// Follows the menus of every window.
#[derive(Clone, Debug)]
pub struct Host(mpsc::UnboundedSender<Order>);

impl Host {
    /// Serves on the session bus until the process exits. Without a bus, or
    /// with another registrar on it, apps keep their menus to themselves.
    #[must_use]
    pub fn start<S: Menued>(remote: Remote<S>) -> Self {
        let (orders, ordered) = mpsc::unbounded_channel();
        let server = Server::new(Arc::new(move |window, menus| {
            remote.run(move |session: &mut S| session.app_menus_changed(window, menus));
        }));
        let spawned = std::thread::Builder::new()
            .name("app-menus".into())
            .spawn(move || Self::run(server, ordered));
        if let Err(e) = spawned {
            warn!("app menus: {e}");
        }
        Self(orders)
    }

    fn run(server: Server, ordered: mpsc::UnboundedReceiver<Order>) {
        let result = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(zbus::Error::from)
            .and_then(|runtime| runtime.block_on(server.serve(Builder::session(), ordered)));
        if let Err(e) = result {
            warn!("app menus: {e}");
        }
    }

    /// Passes on what happened to a window.
    pub fn tell(&self, order: Order) {
        // Without a bus nobody listens, and there are no menus either.
        let _ = self.0.send(order);
    }
}
