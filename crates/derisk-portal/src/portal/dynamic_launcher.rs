//! Apps that add others to the person's apps, as a browser does with a page.

use std::collections::HashMap;

use ashpd::zbus::{
    Connection, OwnedVariant, Variant, fdo, interface,
    message::Header,
    wire::{OwnedObjectPath, Type},
};
use derisk_decode::Decoder;
use derisk_dialogs::{Field, Picture, Question};
use derisk_words::t;
use serde::Deserialize;

use crate::{
    apps::Apps,
    dialogs::Dialogs,
    options::Options,
    request::{End, Reply, Request},
};

/// What an app wants to add.
#[derive(Deserialize, Type)]
#[zbus(crate = "ashpd::zbus::wire")]
struct Call {
    handle: OwnedObjectPath,
    app_id: String,
    parent_window: String,
    name: String,
    icon: OwnedVariant,
    options: Options,
}

impl Call {
    /// The icon's file, a `GBytesIcon` of GLib's: `("bytes", <[…]>)`.
    fn file(&self) -> Option<Vec<u8>> {
        let mut icon = &*self.icon;
        while let Variant::Variant(inner) = icon {
            icon = inner;
        }
        let Variant::Structure(icon) = icon else {
            return None;
        };
        let [Variant::Str(kind), Variant::Variant(bytes)] = icon.fields() else {
            return None;
        };
        let bytes = bytes.try_clone().ok()?;
        (kind.as_str() == "bytes").then(|| Vec::try_from(bytes).ok())?
    }

    /// What the picture in `file` looks like, small. It is another program's,
    /// so a process that can do nothing else decodes it.
    async fn picture(file: Vec<u8>) -> Option<Picture> {
        let decode = move || {
            let decoded = Decoder::decode(&file)
                .inspect_err(|error| tracing::warn!("the app's picture: {error}"))
                .ok()?;
            // As large as it is drawn on a screen with twice the pixels.
            let small = decoded.thumbnail(96, 96).into_rgba8();
            let (width, height) = small.dimensions();
            Some(Picture::new(width, height, small.into_raw()))
        };
        tokio::task::spawn_blocking(decode).await.ok()?
    }

    fn question(&mut self, picture: Option<Picture>) -> Question {
        let name = Field::new("name", t!("Name"), &*self.name).needed();
        let name = match self.options.take("editable_name") {
            Some(false) => name.fixed(),
            _ => name,
        };
        let app = Apps::name(&self.app_id);
        // The address the new app opens, and not what it says of itself.
        let target = self.options.text("target");
        Question::new(t!("Add this to your apps?"))
            .from_app(&*self.app_id, &*self.parent_window)
            .because(t!("%{app} wants to add it.", app), target)
            .buttons(t!("Add"), t!("Cancel"))
            .picture(picture)
            .field(name)
    }
}

/// `org.freedesktop.impl.portal.DynamicLauncher`.
pub struct DynamicLauncher {
    /// The version of the interface that this is.
    version: u32,
    /// The kinds that can be added, apps and pages, a bit each.
    kinds: u32,
    /// What an app is told that wants to add others without asking: no.
    refusal: u32,
    dialogs: Dialogs,
}

#[interface(
    name = "org.freedesktop.impl.portal.DynamicLauncher",
    crate = "ashpd::zbus"
)]
impl DynamicLauncher {
    #[zbus(property(emits_changed_signal = "const"), name = "version")]
    fn version(&self) -> u32 {
        self.version
    }

    #[zbus(property(emits_changed_signal = "const"))]
    fn supported_launcher_types(&self) -> u32 {
        self.kinds
    }

    #[zbus(out_args("response", "results"))]
    async fn prepare_install(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
        mut call: Call,
    ) -> fdo::Result<Reply> {
        let request = Request::from(&header, connection, &self.dialogs).await?;
        let Some(file) = call.file() else {
            return Ok(End::Closed.reply());
        };
        let picture = self.dialogs.on_runtime(Call::picture(file)).await;
        let question = call.question(picture);
        let answer = request.show(&call.handle, async |window| {
            window.question(&question).await
        });
        Ok(match answer.await? {
            Some(answer) if answer.is_yes() => {
                let icon = Variant::Variant(Box::new(call.icon.into()));
                let name = answer.field("name").to_owned();
                let results = HashMap::from([("name", name.into()), ("icon", icon)]);
                (End::Done as u32, results)
            }
            Some(_) => End::Declined.reply(),
            None => End::Closed.reply(),
        })
    }

    /// Whether an app may add others without asking the person.
    fn request_install_token(&self, app_id: &str, options: Options) -> u32 {
        drop(options);
        tracing::info!(app_id, "asks to add apps without asking the person");
        self.refusal
    }
}

impl DynamicLauncher {
    /// The portal, which asks in `dialogs`.
    #[must_use]
    pub const fn new(dialogs: Dialogs) -> Self {
        Self {
            version: 1,
            kinds: 1 | 2,
            refusal: End::Closed as u32,
            dialogs,
        }
    }
}
