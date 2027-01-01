//! A request the frontend makes of a portal, and can take back.
//!
//! ashpd's own portals say "declined" when the app gave up too, which the
//! frontend and `LosOS` then remember as the person's no. The portals here
//! tell the three ends apart.

use std::{collections::HashMap, io};

use ashpd::zbus::{Connection, Variant, fdo, interface, message::Header, wire::OwnedObjectPath};

use crate::{
    dialogs::{Dialogs, Opening},
    frontend::Frontend,
};

/// What a portal answers: how it ended, and with what.
pub(crate) type Reply = (u32, HashMap<&'static str, Variant<'static>>);

/// How a request ended, as the portals number it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum End {
    /// The person agreed.
    Done = 0,
    /// The person said no.
    Declined = 1,
    /// Neither: the window was closed, or the app took its request back.
    Closed = 2,
}

impl End {
    /// The reply with nothing but this.
    pub(crate) fn reply(self) -> Reply {
        (self as u32, HashMap::new())
    }
}

/// The object at the request's handle while its window is open.
struct Handle {
    dialogs: Dialogs,
    token: String,
}

#[interface(name = "org.freedesktop.impl.portal.Request", crate = "ashpd::zbus")]
impl Handle {
    async fn close(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
    ) -> fdo::Result<()> {
        Frontend::authorize(connection, &header).await?;
        self.dialogs.close(&self.token);
        Ok(())
    }
}

/// A request that is being answered.
pub(crate) struct Request<'a> {
    connection: &'a Connection,
    dialogs: &'a Dialogs,
}

impl<'a> Request<'a> {
    /// One on `connection`, from the caller of `header`, if that is the
    /// frontend.
    pub(crate) async fn from(
        header: &Header<'_>,
        connection: &'a Connection,
        dialogs: &'a Dialogs,
    ) -> fdo::Result<Self> {
        Frontend::authorize(connection, header).await?;
        Ok(Self {
            connection,
            dialogs,
        })
    }

    /// What the window for `handle` is known by: two apps may name their
    /// requests the same.
    pub(crate) fn token(handle: &OwnedObjectPath) -> String {
        handle.as_str().to_owned()
    }

    /// Has the person answer in the window that `show` opens. The app can
    /// take the request back until it does.
    pub(crate) async fn show<Answer>(
        &self,
        handle: &OwnedObjectPath,
        show: impl AsyncFnOnce(Opening) -> io::Result<Option<Answer>>,
    ) -> fdo::Result<Option<Answer>> {
        let token = Self::token(handle);
        let opening = self.dialogs.expect(&token);
        let object = Handle {
            dialogs: self.dialogs.clone(),
            token,
        };
        let server = self.connection.object_server();
        server.at(handle, object).await?;
        let answer = show(opening).await;
        server.remove::<Handle, _>(handle).await?;
        answer.map_err(|error| fdo::Error::Failed(error.to_string()))
    }
}
