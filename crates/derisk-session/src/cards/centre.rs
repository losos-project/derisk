//! The notification centre, which is a section of the palette.

use derisk_actions::action::Action;
use derisk_gpui_shell::{cards::Reply, icon::Icon};
use derisk_shell::{
    notification_stack::{Reason, centre::Order},
    privacy_display::Area,
};
use mcsapi::WindowId;
use serde_json::Value;
use tracing::{debug, warn};

use crate::{SHELL, Session};

/// What the rows were made from, so that they are made again only when it
/// changed.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Listed {
    revision: u64,
    day: (i32, u8, u8),
    covered: bool,
}

impl Session {
    /// Puts the notifications in the palette while it is open.
    pub(crate) fn list_notifications(&mut self) {
        if !self.shell.palette_visible() {
            return;
        }
        let today = self.shell.clock;
        let listed = Listed {
            revision: self.notifications.stack().revision(),
            day: (today.year, today.month, today.day),
            covered: self.shell.privacy_cover == Some(Area::Notifications),
        };
        if self.cards.listed == Some(listed) {
            return;
        }
        self.cards.listed = Some(listed);
        let name = |n: &_| self.sender(n);
        let rows = self.notifications.listing(&today, listed.covered, name);
        let sources = &mut self.shell.palette_sources;
        if let Err(e) = sources.register(Order::source().into(), rows, Some(SHELL)) {
            debug!(error = e, "notifications are not in the palette");
        }
        self.redraw = true;
    }

    /// Carries out what was picked there.
    pub(crate) fn notification_order(&mut self, command: &Value) {
        match serde_json::from_value(command.clone()) {
            Ok(Order::Open { id }) => self.open_notification(id),
            Ok(Order::Dismiss { id }) => self.notifications.close(id, Reason::Dismissed),
            Ok(Order::DismissAll) => self.notifications.clear(),
            Err(e) => warn!(%command, "not for the notification centre: {e}"),
        }
        self.redraw = true;
    }

    /// Does what a click on the card does. One without an action opens its
    /// app, or its card again when it has buttons or the app is not known.
    fn open_notification(&mut self, id: u32) {
        let Some(n) = self.notifications.stack().get(id) else {
            return;
        };
        if n.default_action {
            self.cards_reply(Reply::Open(id));
            return;
        }
        let app = self.notifications.app(id).filter(|_| n.actions.is_empty());
        let Some(app) = app.filter(|app| self.shell.apps.knows(app)) else {
            self.notifications.recall(id);
            return;
        };
        let app = app.to_owned();
        let window = self.window_of(&app).map(WindowId::get);
        self.notifications.close(id, Reason::Dismissed);
        self.dispatch(vec![
            window.map_or(Action::Launch { app }, |window| Action::Focus { window }),
        ]);
    }

    /// An open window of `app`.
    fn window_of(&self, app: &str) -> Option<WindowId> {
        let name = self.shell.apps.look(app).name;
        let workspaces = self.shell.workspaces().iter();
        let mut windows = workspaces.flat_map(|&workspace| self.shell.windows_on(workspace));
        windows.find(|&window| {
            let label = self.shell.window_label(window);
            label.is_some_and(|(id, _)| self.shell.apps.look(id).name == name)
        })
    }

    /// The picture of the app that sent `id`, or `glyph`. A client wrote its
    /// name, so one that is a path is not opened.
    pub(crate) fn notification_icon(&mut self, id: u32, glyph: &str) -> Icon {
        let app = self.notifications.app(id);
        let icon = if let Some(app) = app.filter(|app| self.shell.apps.knows(app)) {
            self.shell.apps.look(app).icon
        } else {
            let n = self.notifications.stack().get(id);
            let name = n.map(|n| n.app_icon.as_str());
            name.filter(|name| !name.contains('/')).unwrap_or_default()
        };
        let covered = self.shell.privacy_cover == Some(Area::Notifications);
        let file = (!covered).then(|| self.icons.file(icon)).flatten();
        file.map_or_else(|| Icon::Action(glyph.to_owned()), Icon::File)
    }
}
