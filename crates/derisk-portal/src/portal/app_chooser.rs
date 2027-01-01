//! Which app opens a file or a link of another app's.

use std::collections::HashMap;

use ashpd::zbus::{
    Connection, fdo, interface,
    message::Header,
    wire::{OwnedObjectPath, Type},
};
use derisk_dialogs::Offer;
use serde::Deserialize;

use crate::{
    apps::Apps,
    dialogs::Dialogs,
    frontend::Frontend,
    options::Options,
    request::{End, Reply, Request},
};

/// What is to be opened, and the IDs of the apps that do.
#[derive(Deserialize, Type)]
#[zbus(crate = "ashpd::zbus::wire")]
struct Call {
    handle: OwnedObjectPath,
    app_id: String,
    parent_window: String,
    choices: Vec<String>,
    options: Options,
}

impl Call {
    fn offer(&mut self) -> Offer {
        let choices = std::mem::take(&mut self.choices);
        let apps = Apps::offered(choices, &self.options.text("last_choice"));
        let what = ["filename", "uri"].map(|name| self.options.text(name));
        let what = what.into_iter().find(|what| !what.is_empty());
        Offer::new(what.unwrap_or_default(), &*self.parent_window, apps)
    }
}

/// `org.freedesktop.impl.portal.AppChooser`.
pub struct AppChooser {
    /// The version of the interface that this is.
    version: u32,
    dialogs: Dialogs,
}

#[interface(name = "org.freedesktop.impl.portal.AppChooser", crate = "ashpd::zbus")]
impl AppChooser {
    #[zbus(property(emits_changed_signal = "const"), name = "version")]
    fn version(&self) -> u32 {
        self.version
    }

    #[zbus(out_args("response", "results"))]
    async fn choose_application(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
        mut call: Call,
    ) -> fdo::Result<Reply> {
        let request = Request::from(&header, connection, &self.dialogs).await?;
        tracing::debug!(app_id = call.app_id, "has something to open");
        let offer = call.offer();
        let chosen = request.show(&call.handle, async |window| {
            window.ask::<_, String>("open-with", &offer, &[]).await
        });
        Ok(match chosen.await? {
            Some(app) => {
                let results = HashMap::from([("choice", app.into())]);
                (End::Done as u32, results)
            }
            None => End::Declined.reply(),
        })
    }

    /// An app was added or removed while the person chooses.
    async fn update_choices(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
        handle: OwnedObjectPath,
        choices: Vec<String>,
    ) -> fdo::Result<()> {
        Frontend::authorize(connection, &header).await?;
        let offer = Offer::new("", "", Apps::offered(choices, ""));
        self.dialogs.tell(&Request::token(&handle), &offer);
        Ok(())
    }
}

impl AppChooser {
    /// The portal, which asks in `dialogs`.
    #[must_use]
    pub const fn new(dialogs: Dialogs) -> Self {
        Self {
            version: 2,
            dialogs,
        }
    }
}
