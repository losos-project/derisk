//! Following one item: what it shows and what changes.

mod click;

use std::time::Duration;

use derisk_actions::tray::TrayIcon;
use tokio::sync::mpsc;
use tracing::{debug, warn};
use zbus::{
    Connection, MatchRule, Message, MessageStream, export::ordered_stream::OrderedStreamExt,
    fdo::PropertiesProxy, message,
};

use crate::{Change, Report, icon::Icon, menu::Menu, props::Props, sandbox::Sandbox};

/// What of an item is out of date.
#[derive(Clone, Copy, Default)]
struct Stale {
    looks: bool,
    menu: bool,
}

/// An app's item.
pub(super) struct Item {
    pub(super) bus: Connection,
    /// Its ID in the tray.
    pub(super) id: String,
    /// Its app's own name on the bus, `:1.5`.
    pub(super) name: String,
    pub(super) path: String,
    pub(super) files: Sandbox,
    pub(super) report: Report,
}

/// What was last read of an item.
#[derive(Default)]
struct Seen {
    item: TrayIcon,
    menu: Option<Menu>,
    /// Whether it says to keep out of sight.
    passive: bool,
}

impl Item {
    /// Its interface.
    const INTERFACE: &str = "org.kde.StatusNotifierItem";
    /// How long to wait for more to change before reading it again: some
    /// apps send a signal for each property, and some animate their icon.
    const SETTLE: Duration = Duration::from_millis(60);

    /// Shows the item and keeps it up to date, and passes `picks` on to its
    /// app. Goes on until its app has left the bus, when it is stopped.
    pub(super) async fn follow(self, mut picks: mpsc::UnboundedReceiver<Option<String>>) {
        let ended = async {
            // Before anything is read, so that no change is missed.
            let rule = MatchRule::builder()
                .msg_type(message::Type::Signal)
                .sender(self.name.as_str())
                .build()?;
            let mut signals = MessageStream::for_match_rule(rule, &self.bus, None).await?;
            let mut seen = Seen::default();
            seen.item.opens_menu = !self.takes_clicks().await;
            let mut stale = Stale {
                looks: true,
                menu: true,
            };
            loop {
                self.read(&mut seen, stale).await?;
                stale = Stale::default();
                while !(stale.looks || stale.menu) {
                    tokio::select! {
                        signal = signals.next() => {
                            let Some(signal) = signal else { return Ok(()) };
                            stale = self.told(&seen, stale, &signal?);
                        }
                        pick = picks.recv() => {
                            let Some(pick) = pick else { return Ok(()) };
                            self.click(&mut seen, pick).await;
                        }
                    }
                }
                tokio::time::sleep(Self::SETTLE).await;
                while let Ok(Some(signal)) =
                    tokio::time::timeout(Duration::ZERO, signals.next()).await
                {
                    stale = self.told(&seen, stale, &signal?);
                }
            }
        };
        let ended: zbus::Result<()> = ended.await;
        if let Err(error) = ended {
            warn!(item = self.id, "tray: {error}");
            (self.report)(Change::Gone(self.id));
        }
    }

    /// What `signal` makes out of date, beside what is.
    fn told(&self, seen: &Seen, stale: Stale, signal: &Message) -> Stale {
        let header = signal.header();
        let path = header.path().map(zbus::ObjectPath::as_str);
        let menu = seen.menu.as_ref().map(Menu::path);
        match header.interface().map(zbus::names::InterfaceName::as_str) {
            Some(Self::INTERFACE | "org.freedesktop.DBus.Properties")
                if path == Some(&self.path) =>
            {
                Stale {
                    looks: true,
                    ..stale
                }
            }
            Some(Menu::INTERFACE) if path == menu => Stale {
                menu: true,
                ..stale
            },
            _ => stale,
        }
    }

    /// Reads what is out of date and reports what there is to show.
    async fn read(&self, seen: &mut Seen, stale: Stale) -> zbus::Result<()> {
        if stale.looks {
            let props = PropertiesProxy::new(&self.bus, self.name.as_str(), self.path.as_str());
            let props = props.await?.get_all(Self::INTERFACE.try_into()?).await?;
            self.look(seen, &Props(props)).await?;
        }
        if (stale.menu || seen.item.menu.is_empty())
            && let Some(menu) = &seen.menu
        {
            match menu.layout().await {
                Ok(root) => seen.item.menu = root.entries(),
                Err(error) => debug!(item = self.id, "its menu: {error}"),
            }
        }
        (self.report)(if seen.passive {
            Change::Gone(self.id.clone())
        } else {
            Change::Shown(seen.item.clone())
        });
        Ok(())
    }

    /// Takes over the item's `props`.
    async fn look(&self, seen: &mut Seen, props: &Props) -> zbus::Result<()> {
        let title = props.text("Title").or_else(|| props.tooltip());
        let title = title.or_else(|| props.text("Id")).unwrap_or(&self.id);
        title.clone_into(&mut seen.item.title);
        seen.item.id.clone_from(&self.id);
        seen.passive = props.text("Status") == Some("Passive");
        seen.item.opens_menu |= props.flag("ItemIsMenu") == Some(true);
        let icon = Icon {
            props,
            files: &self.files,
        };
        seen.item.icon = icon.find().unwrap_or_default().shape();
        // Qt's name for having none.
        let menu = props.text("Menu").filter(|path| *path != "/NO_DBUSMENU");
        if menu != seen.menu.as_ref().map(Menu::path) {
            seen.item.menu = Vec::new();
            seen.menu = None;
            if let Some(path) = menu {
                let menu = Menu::at(&self.bus, &self.name, path).await?;
                menu.prepare(Menu::ROOT).await;
                seen.menu = Some(menu);
            }
        }
        Ok(())
    }
}
