//! What the session is for the whole desktop on the system's and the
//! session's bus.

use derisk_actions::systemd;
use derisk_dm::pam;
use derisk_notifications::notifications;
use derisk_screensaver::ScreenSaver;
use derisk_services::updates::Units;
use derisk_shell::updates::Teller;
use mcsapi_compositor::Remote;

use crate::Session;

impl Session {
    /// Starts all of it. Only for the real session: a nested one would take
    /// its parent's place as the logind session's agent, and shares its
    /// session bus, where the parent (or the person's own server) already
    /// owns the names.
    pub(super) fn serve_desktop(remote: &Remote<Self>) {
        if let Some(session_id) = systemd::session_id() {
            let user = pam::current_user().unwrap_or_default();
            derisk_polkit::start(session_id, user, remote.clone());
        }
        notifications::start(remote.clone());
        ScreenSaver::start(remote.clone());
        derisk_tray::Host::start(remote.clone());
        let updates = remote.clone();
        Units::start(move |unit, update| {
            updates.run(move |session: &mut Self| {
                session.update_told(Teller::Unit(unit), update);
            });
        });
        let menus = derisk_app_menus::Host::start(remote.clone());
        remote.run(|session: &mut Self| session.app_menus = Some(menus));
    }
}
