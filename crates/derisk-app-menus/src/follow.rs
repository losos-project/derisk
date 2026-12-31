//! Following the menus of one window.

use std::{sync::mpsc::Sender, time::Duration};

use derisk_bar::Menu;
use mcsapi_compositor::BusMenu;
use tokio::{sync::mpsc, time};
use tracing::{debug, warn};
use zbus::{Connection, MatchRule, Message, MessageStream, message};

use crate::{Report, dbusmenu::Dbusmenu, gtk::Gtk, room::Room};

/// What the person does with a window's menus.
pub(crate) enum Ask {
    /// Opens the menu of that title. The sender is told once it is read.
    Show(String, Sender<()>),
    /// Picks an entry.
    Pick(String),
}

/// Where the menus come from.
enum Source {
    Dbusmenu(Dbusmenu),
    Gtk(Gtk),
}

impl Source {
    /// The menus at `menu`, of the app with `name` on the bus.
    async fn at(bus: &Connection, name: &str, menu: &BusMenu) -> zbus::Result<Self> {
        match menu {
            BusMenu::Dbusmenu { path, .. } => {
                Dbusmenu::at(bus, name, path).await.map(Self::Dbusmenu)
            }
            BusMenu::Gtk(menu) => Gtk::at(bus, name, menu).await.map(Self::Gtk),
        }
    }

    fn told(&mut self, signal: &Message) -> bool {
        match self {
            Self::Dbusmenu(menus) => menus.told(signal),
            Self::Gtk(menus) => menus.told(signal),
        }
    }

    async fn read(&mut self) -> zbus::Result<Vec<Menu>> {
        match self {
            Self::Dbusmenu(menus) => menus.read().await,
            Self::Gtk(menus) => menus.read().await,
        }
    }

    async fn show(&mut self, title: &str) -> zbus::Result<()> {
        match self {
            Self::Dbusmenu(menus) => menus.show(title).await,
            Self::Gtk(menus) => {
                menus.show(title).await;
                Ok(())
            }
        }
    }

    async fn pick(&mut self, item: &str) -> zbus::Result<()> {
        match self {
            Self::Dbusmenu(menus) => menus.pick(item).await,
            Self::Gtk(menus) => menus.pick(item).await,
        }
    }
}

/// Follows a window's menus.
pub(crate) struct Follower {
    pub(crate) bus: Connection,
    pub(crate) window: u64,
    /// Where the menus are.
    pub(crate) menu: BusMenu,
    /// The app's own name on the bus.
    pub(crate) name: String,
    pub(crate) report: Report,
}

impl Follower {
    /// How long changes gather before they are read.
    const SETTLE: Duration = Duration::from_millis(60);
    /// How many signals may wait while the app answers.
    const WAITING: usize = 4096;

    /// Follows them until the session or the app is gone.
    pub(crate) async fn follow(self, mut asks: mpsc::UnboundedReceiver<Ask>) {
        let window = self.window;
        let report = self.report.clone();
        if let Err(error) = self.run(&mut asks).await {
            warn!(window, "an app's menus: {error}");
        }
        report(window, Vec::new());
        // Whoever opens one of them gets no answer, at once.
        while asks.recv().await.is_some() {}
    }

    async fn run(&self, asks: &mut mpsc::UnboundedReceiver<Ask>) -> zbus::Result<()> {
        // Before the first read, so that no change goes unseen.
        let mut signals = self.signals().await?;
        let mut source = Source::at(&self.bus, &self.name, &self.menu).await?;
        let mut had = Vec::new();
        self.read(&mut source, &mut had).await;
        let mut waiting = None;
        loop {
            let ask = if let Some(ask) = waiting.take() {
                Some(ask)
            } else {
                tokio::select! {
                    ask = asks.recv() => {
                        let Some(ask) = ask else { return Ok(()) };
                        Some(ask)
                    }
                    signal = signals.recv() => {
                        let Some(signal) = signal else {
                            return Err(zbus::Error::Failure("too many changes".into()));
                        };
                        if !source.told(&signal) {
                            continue;
                        }
                        // What the person does comes before the rest of it.
                        let ask = time::timeout(Self::SETTLE, asks.recv()).await;
                        waiting = ask.ok().flatten();
                        None
                    }
                }
            };
            let mut ready = None;
            let done = match ask {
                Some(Ask::Show(title, sender)) => {
                    ready = Some(sender);
                    source.show(&title).await
                }
                Some(Ask::Pick(item)) => source.pick(&item).await,
                None => Ok(()),
            };
            if let Err(error) = done {
                debug!(window = self.window, "an app's menus: {error}");
            }
            // What came before the app's answers belongs to them.
            while let Ok(signal) = signals.try_recv() {
                source.told(&signal);
            }
            self.read(&mut source, &mut had).await;
            if let Some(ready) = ready {
                let _ = ready.send(());
            }
        }
    }

    /// Tells the session of the menus, if they are not as they were.
    async fn read(&self, source: &mut Source, had: &mut Vec<Menu>) {
        match source.read().await {
            Ok(menus) => {
                let menus = Room::fit(menus);
                if menus != *had {
                    had.clone_from(&menus);
                    (self.report)(self.window, menus);
                }
            }
            // It may not have them yet, and says when it has.
            Err(error) => debug!(window = self.window, "an app's menus: {error}"),
        }
    }

    /// The app's signals. They are taken off the connection as they come:
    /// one that waited there would hold up the answers behind it.
    async fn signals(&self) -> zbus::Result<mpsc::Receiver<Message>> {
        let rule = MatchRule::builder()
            .msg_type(message::Type::Signal)
            .sender(self.name.clone())
            .build()?;
        let mut stream = MessageStream::for_match_rule(rule, &self.bus, None).await?;
        let (sender, signals) = mpsc::channel(Self::WAITING);
        tokio::spawn(async move {
            use zbus::export::ordered_stream::OrderedStreamExt as _;
            // Ends with the follower, or when it is too much for it.
            loop {
                tokio::select! {
                    () = sender.closed() => return,
                    signal = stream.next() => {
                        let Some(signal) = signal else { return };
                        // One that cannot be read says nothing.
                        let Ok(signal) = signal else { continue };
                        if sender.try_send(signal).is_err() {
                            return;
                        }
                    }
                }
            }
        });
        Ok(signals)
    }
}
