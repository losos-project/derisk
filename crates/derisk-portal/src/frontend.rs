//! xdg-desktop-portal, the only program the portals answer.

use ashpd::zbus::{Connection, fdo, fdo::DBusProxy, message::Header};

/// The name it owns.
pub(crate) const NAME: &str = "org.freedesktop.portal.Desktop";

/// The portal frontend, which has checked who the app is.
pub(crate) struct Frontend;

impl Frontend {
    /// Refuses a call from anyone else, as ashpd's portals do.
    pub(crate) async fn authorize(connection: &Connection, header: &Header<'_>) -> fdo::Result<()> {
        let owner = DBusProxy::new(connection)
            .await?
            .get_name_owner(NAME.try_into()?)
            .await;
        if owner.is_ok_and(|owner| header.sender() == Some(&*owner)) {
            return Ok(());
        }
        Err(fdo::Error::AccessDenied(format!(
            "only the owner of {NAME} may ask"
        )))
    }
}
