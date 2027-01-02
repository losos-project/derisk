//! The socket for apps in a sandbox, which answers what [`App`] lets them ask.

use std::os::unix::net::UnixStream;

use derisk_ipc::ipc::App;
use derisk_shell_ui::theme::ForApps;
use derisk_tray::Origin;
use mcsapi_compositor::Remote;
use nix::sys::socket::{getsockopt, sockopt::PeerCredentials};

use super::{
    Result,
    agent_socket::{PrivateSocket, serve_agent},
    session::Session,
};

pub(super) struct AppSocket;

impl AppSocket {
    /// Binds it in the folder that an app can have without the agent socket.
    pub(super) fn open(remote: Remote<Session>) -> Result<()> {
        let Some(dir) = ForApps::dir() else {
            return Ok(());
        };
        let listener = PrivateSocket::bind(&dir.join("agent.sock"))?;
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                // Anyone else has the agent socket.
                let Some(app) = Self::peer(&stream) else {
                    continue;
                };
                let remote = remote.clone();
                std::thread::spawn(move || serve_agent(stream, &remote, Some(&app)));
            }
        });
        Ok(())
    }

    /// The Flatpak app at the other end of `stream`.
    fn peer(stream: &UnixStream) -> Option<App> {
        let process = getsockopt(stream, PeerCredentials).ok()?.pid();
        Origin::app(u32::try_from(process).ok()?).map(App::new)
    }
}
