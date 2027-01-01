//! The desktop's top bar, which shows how far app updates are while this
//! app may be behind other windows, or minimized.

use std::{
    io::{BufRead, BufReader, Write},
    os::unix::net::UnixStream,
    path::{Path, PathBuf},
    time::Duration,
};

use derisk_words::t;
use serde_json::json;

use crate::flatpak;

/// The connection to derisk's session, which shows the updates until it is
/// closed. Any other desktop has none, and nothing shows.
pub(super) struct TopBar {
    session: Option<BufReader<UnixStream>>,
    told: Option<u8>,
}

impl TopBar {
    /// How long the session may take to answer before it is left alone.
    const PATIENCE: Duration = Duration::from_secs(1);

    /// The one of the desktop this runs on.
    pub(super) fn here() -> Self {
        let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
        Self::at(&runtime.unwrap_or_default().join("derisk/agent.sock"))
    }

    fn at(socket: &Path) -> Self {
        let session = UnixStream::connect(socket).ok().filter(|session| {
            let patience = Some(Self::PATIENCE);
            session.set_read_timeout(patience).is_ok()
                && session.set_write_timeout(patience).is_ok()
        });
        Self {
            session: session.map(BufReader::new),
            told: None,
        }
    }

    /// Shows how far flatpak is, if `line`, which it printed, says so.
    pub(super) fn printed(&mut self, line: &str) {
        let percent = flatpak::overall(line);
        if percent.is_none() || percent == self.told {
            return;
        }
        self.told = percent;
        let answered = self.session.as_mut().is_some_and(|session| {
            let says = json!({"method": "register_indicator", "indicator": {
                "id": "app-updates",
                "label": t!("Downloading app updates"),
                "svg": include_str!("../../../data/app-updates.svg"),
                "percent": percent,
                "opens": {"app": "org.derisk.store", "action": "installed"},
            }});
            writeln!(session.get_mut(), "{says}").is_ok()
                && matches!(session.read_line(&mut String::new()), Ok(1..))
        });
        if !answered {
            self.session = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::net::UnixListener;

    use serde_json::Value;

    use super::*;

    #[test]
    fn the_session_hears_of_each_step_once_and_of_the_end() {
        let socket = std::env::temp_dir().join(format!("derisk-store-bar-{}", std::process::id()));
        let _ = std::fs::remove_file(&socket);
        let listener = UnixListener::bind(&socket).unwrap();
        let session = std::thread::spawn(move || {
            let (mut store, _) = listener.accept().unwrap();
            let lines = BufReader::new(store.try_clone().unwrap()).lines();
            lines
                .map(|line| {
                    writeln!(store, r#"{{"ok":true}}"#).unwrap();
                    let request: Value = serde_json::from_str(&line.unwrap()).unwrap();
                    assert_eq!(request["method"], "register_indicator");
                    request["indicator"]["percent"].as_u64()
                })
                .collect::<Vec<_>>()
        });
        let mut bar = TopBar::at(&socket);
        for line in [
            "Looking for updates…",
            "Updating 1/2…",
            "Updating 1/2…  ██▌  50%  1.2 MB/s",
            "Updating 1/2…  ██▌  50%  1.3 MB/s",
            "Updating 2/2…  ████  100%  1.2 MB/s",
            "Updates complete.",
        ] {
            bar.printed(line);
        }
        drop(bar);
        let heard = session.join().unwrap();
        assert_eq!(heard, [Some(0), Some(25), Some(100)]);
        std::fs::remove_file(&socket).unwrap();
        // No session there: nothing to tell, and nothing waits.
        TopBar::at(&socket).printed("Updating… 5%");
    }
}
