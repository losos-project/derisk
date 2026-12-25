//! The session's screen saver and logind, as far as the portal can tell.

use std::{
    io::Read as _,
    os::{fd::OwnedFd as Fd, unix::net::UnixStream},
    sync::{Arc, Mutex},
    time::Duration,
};

use ashpd::zbus::{self, Connection, interface, object_server::SignalEmitter, wire::OwnedFd};

use crate::bus::Bus;

const SAVER_PATH: &str = "/org/freedesktop/ScreenSaver";

type Asked = Arc<Mutex<Vec<String>>>;

struct Saver {
    asked: Asked,
    locked: bool,
}

#[interface(name = "org.freedesktop.ScreenSaver", crate = "ashpd::zbus")]
impl Saver {
    fn inhibit(&self, app: &str, reason: &str) -> u32 {
        self.asked.lock().unwrap().push(format!("{app}: {reason}"));
        7
    }

    fn un_inhibit(&self, cookie: u32) {
        assert_eq!(cookie, 7);
        self.asked.lock().unwrap().pop();
    }

    fn get_active(&self) -> bool {
        self.locked
    }

    #[zbus(signal)]
    async fn active_changed(emitter: &SignalEmitter<'_>, active: bool) -> zbus::Result<()>;
}

struct Logind(Asked, Arc<Mutex<Option<UnixStream>>>);

#[interface(name = "org.freedesktop.login1.Manager", crate = "ashpd::zbus")]
impl Logind {
    fn inhibit(&self, what: &str, who: &str, why: &str, mode: &str) -> OwnedFd {
        let (ours, theirs) = UnixStream::pair().unwrap();
        *self.1.lock().unwrap() = Some(ours);
        let lock = format!("{what} {who}: {why}, {mode}");
        self.0.lock().unwrap().push(lock);
        OwnedFd::from(Fd::from(theirs))
    }
}

/// Both, on one connection.
pub struct StandIn {
    connection: Connection,
    screen: Asked,
    locks: Asked,
    lock: Arc<Mutex<Option<UnixStream>>>,
}

impl StandIn {
    pub async fn start(bus: &Bus) -> Self {
        let connection = bus.connect().await;
        let (screen, locks) = (Asked::default(), Asked::default());
        let lock = Arc::default();
        let server = connection.object_server();
        let logind = Logind(Arc::clone(&locks), Arc::clone(&lock));
        let saver = Saver {
            asked: screen.clone(),
            locked: false,
        };
        server.at(SAVER_PATH, saver).await.unwrap();
        server.at("/org/freedesktop/login1", logind).await.unwrap();
        for name in ["org.freedesktop.ScreenSaver", "org.freedesktop.login1"] {
            connection.request_name(name).await.unwrap();
        }
        Self {
            connection,
            screen,
            locks,
            lock,
        }
    }

    /// Who keeps the screen on now.
    pub fn screen(&self) -> Vec<String> {
        self.screen.lock().unwrap().clone()
    }

    /// The locks logind was asked for.
    pub fn locks(&self) -> Vec<String> {
        self.locks.lock().unwrap().clone()
    }

    /// Waits until the last lock is let go of.
    pub async fn unlocked(&self) {
        let mut lock = self.lock.lock().unwrap().take().unwrap();
        let closed = tokio::task::spawn_blocking(move || {
            lock.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            lock.read(&mut [0])
        });
        assert_eq!(closed.await.unwrap().unwrap(), 0);
    }

    /// Locks the screen.
    pub async fn lock(&self) {
        let emitter = SignalEmitter::new(&self.connection, SAVER_PATH).unwrap();
        Saver::active_changed(&emitter, true).await.unwrap();
    }
}
