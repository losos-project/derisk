//! Asking the person before a portal request goes through.
//!
//! The frontend leaves some consent to the backend: an interactive
//! screenshot and a wallpaper with a preview are both supposed to show the
//! person something before they happen. Doing them silently would let any
//! app take the screen or change the background by setting one flag, so
//! this backend asks first.
//!
//! It asks with derisk's own dialog, `derisk-gpui ask`: an mcsapi
//! `NativeDialog` on the desktop theme, run as a process because this
//! service has no windows, answering with its exit status. Where that
//! binary is not installed it falls back to the
//! `org.freedesktop.impl.portal.Access` dialog of the GTK backend, the same
//! dialog the frontend itself uses for the non-interactive cases.

mod dialog;

use std::collections::HashMap;

use ashpd::zbus::{self, ObjectPath, OwnedVariant, Variant};
use dialog::{SHOWING, ask_derisk};

pub use dialog::{dialog_args, dialog_program, run_closable};

/// The backend whose access dialog is used: `$DERISK_PORTAL_ACCESS`, else
/// the GTK backend's bus name.
#[must_use]
pub fn backend() -> String {
    std::env::var("DERISK_PORTAL_ACCESS")
        .unwrap_or_else(|_| "org.freedesktop.impl.portal.desktop.gtk".to_owned())
}

/// The request object path the dialog is shown under, unique per portal
/// request so `close` can find it.
#[must_use]
pub fn handle(token: &str) -> String {
    format!("/org/freedesktop/portal/desktop/request/derisk/{token}")
}

/// What to ask.
pub struct Question<'a> {
    /// The asking app's ID, empty for a host app.
    pub app_id: &'a str,
    /// The asking app's name, the dialog window's title.
    pub app: &'a str,
    /// The app's window, `wayland:<handle>` or empty.
    pub parent_window: &'a str,
    /// The dialog's heading.
    pub title: &'a str,
    /// The line under it.
    pub subtitle: &'a str,
    /// Smaller print.
    pub body: &'a str,
    /// The label on the button that says yes.
    pub grant_label: &'a str,
}

/// Shows the dialog and waits: `Ok(true)` only when the person grants it.
///
/// # Errors
/// When the dialog cannot be started, or the GTK backend does not answer.
pub async fn ask(
    connection: &zbus::Connection,
    token: &str,
    q: &Question<'_>,
) -> zbus::Result<bool> {
    match dialog_program() {
        Some(program) => ask_derisk(&program, token, q)
            .await
            .map_err(|e| zbus::Error::Failure(format!("{}: {e}", program.display()))),
        None => ask_gtk(connection, token, q).await,
    }
}

async fn ask_gtk(
    connection: &zbus::Connection,
    token: &str,
    q: &Question<'_>,
) -> zbus::Result<bool> {
    let handle = handle(token);
    let handle = ObjectPath::try_from(handle.as_str())?;
    let mut options: HashMap<&str, Variant<'_>> = HashMap::new();
    options.insert("modal", Variant::from(true));
    options.insert("grant_label", Variant::from(q.grant_label));
    let reply = connection
        .call_method(
            Some(backend().as_str()),
            "/org/freedesktop/portal/desktop",
            Some("org.freedesktop.impl.portal.Access"),
            "AccessDialog",
            &(
                handle,
                q.app_id,
                q.parent_window,
                q.title,
                q.subtitle,
                q.body,
                options,
            ),
        )
        .await?;
    let (response, _results): (u32, HashMap<String, OwnedVariant>) = reply.body().deserialize()?;
    Ok(response == 0)
}

/// Closes a dialog [`ask`] is still showing for `token`, when the app
/// gives up on its request.
pub async fn close(connection: &zbus::Connection, token: &str) {
    let derisk = SHOWING
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .as_mut()
        .and_then(|showing| showing.remove(token));
    if let Some(close) = derisk {
        let _ = close.send(());
        return;
    }
    let _ = connection
        .call_method(
            Some(backend().as_str()),
            handle(token).as_str(),
            Some("org.freedesktop.impl.portal.Request"),
            "Close",
            &(),
        )
        .await;
}
