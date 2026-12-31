//! Windows of X11 apps. They all come from one process, xwayland-satellite,
//! so which app has one is asked of the X server it runs.

use std::{collections::HashMap, fs, time::Duration};

use tokio::{task, time};
use tracing::debug;
use x11rb::{
    protocol::res::{ClientIdMask, ClientIdSpec, ConnectionExt as _},
    rust_connection::RustConnection,
};

type Failed = Box<dyn std::error::Error + Send + Sync>;

/// An X11 window.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Window {
    /// The process that made it.
    pub(crate) process: u32,
    /// Its class, which its Wayland window has as its app ID.
    pub(crate) class: String,
}

/// An X server.
pub(crate) struct Server {
    /// Its display, `:0`.
    display: String,
}

impl Server {
    /// How long it may take to answer.
    const PATIENCE: Duration = Duration::from_secs(1);

    /// The one that `process` runs, if that is xwayland-satellite, which is
    /// told the display as its first argument.
    pub(crate) fn of(process: u32) -> Option<Self> {
        let command = fs::read(format!("/proc/{process}/cmdline")).ok()?;
        let display = command.split(|byte| *byte == 0).nth(1)?;
        let number = display.strip_prefix(b":")?;
        let number = std::str::from_utf8(number).ok()?.parse::<u16>().ok()?;
        let display = format!(":{number}");
        Some(Self { display })
    }

    /// Those of `windows` it has, by their number.
    pub(crate) async fn windows(self, windows: Vec<u32>) -> HashMap<u32, Window> {
        let asked = task::spawn_blocking(move || self.ask(&windows));
        match time::timeout(Self::PATIENCE, asked).await {
            Ok(Ok(Ok(windows))) => return windows,
            Ok(Ok(Err(error))) => debug!("X11 windows: {error}"),
            Ok(Err(error)) => debug!("X11 windows: {error}"),
            Err(error) => debug!("X11 windows: {error}"),
        }
        HashMap::new()
    }

    fn ask(&self, windows: &[u32]) -> Result<HashMap<u32, Window>, Failed> {
        let (server, _) = RustConnection::connect(Some(&self.display))?;
        let mut known = HashMap::new();
        for &window in windows {
            // Any app can name any number: those that are none are left out.
            let class = x11rb::properties::WmClass::get(&server, window)?;
            let Ok(Some(class)) = class.reply_unchecked() else {
                continue;
            };
            let client = ClientIdSpec {
                client: window,
                mask: ClientIdMask::LOCAL_CLIENT_PID,
            };
            let Ok(clients) = server.res_query_client_ids(&[client])?.reply() else {
                continue;
            };
            let mut processes = clients.ids.iter().flat_map(|id| &id.value);
            if let Some(&process) = processes.next() {
                let class = String::from_utf8_lossy(class.class()).into_owned();
                known.insert(window, Window { process, class });
            }
        }
        Ok(known)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ordinary_program_runs_no_x_server() {
        assert!(Server::of(std::process::id()).is_none());
    }
}
