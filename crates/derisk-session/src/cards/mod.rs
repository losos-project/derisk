//! Apps' notifications, drawn by GPUI: which ones, and what the person did to
//! them.

mod centre;
mod paint;

use std::{path::PathBuf, time::Instant};

use derisk_gpui_shell::cards::{Action, Card, Cards, CardsView, Reply};
use derisk_shell::notification_stack::{DEFAULT_ACTION, Notification};
use derisk_shell_ui::ui::{NotificationInput, to_rect};

use super::{Session, overlay::Link};

/// The session's part of the notifications.
#[derive(Default)]
pub(super) struct Layer {
    pub(super) link: Link<CardsView>,
    /// The screenshots whose cards open them.
    pub(super) pictures: Vec<(u32, PathBuf)>,
    shown: Option<Cards>,
    /// What the palette lists of them.
    listed: Option<centre::Listed>,
}

impl Layer {
    /// How wide a card is.
    const WIDTH: f32 = 360.0;
    /// Between the cards and the edges of the screen.
    const MARGIN: f32 = 12.0;
}

impl Session {
    /// Says which notifications to draw when that changed.
    fn cards_ask(&mut self) {
        let quiet = self.settings.current().notifications.do_not_disturb;
        let output = to_rect(self.shell.output());
        let list = self.notifications.stack().shown(quiet);
        let cards = Cards {
            width: Layer::WIDTH.min(output.width() - 2.0 * Layer::MARGIN),
            list: list.map(|n| self.card(n)).collect(),
        };
        let cards = Some(cards).filter(|cards| !cards.list.is_empty());
        if self.cards.shown != cards {
            self.cards.link.show(cards.clone());
            self.cards.shown = cards;
        }
    }

    /// What the app that sent `n` is called.
    fn sender(&self, n: &Notification) -> String {
        match &n.hints.desktop_entry {
            Some(entry) if n.app_name.is_empty() => self.shell.apps.look(entry).name.into_owned(),
            _ => n.app_name.clone(),
        }
    }

    fn card(&self, n: &Notification) -> Card {
        let actions = n.actions.iter().map(|action| Action {
            key: action.key.clone(),
            label: action.label.clone(),
        });
        Card {
            id: n.id,
            app: self.sender(n),
            summary: n.summary.clone(),
            body: n.body.clone(),
            percent: n.hints.value,
            actions: actions.collect(),
            opens: n.default_action,
        }
    }

    /// Takes what the person did to a card.
    pub(super) fn cards_reply(&mut self, reply: Reply) {
        self.redraw = true;
        if let Reply::Action(id, _) | Reply::Open(id) = reply {
            self.open_picture(id);
        }
        let input = match reply {
            Reply::Action(id, key) => NotificationInput::Action(id, key),
            Reply::Open(id) => NotificationInput::Action(id, DEFAULT_ACTION.to_owned()),
            Reply::Dismiss(id) => NotificationInput::Dismiss(id),
        };
        self.notifications.input(input, Instant::now());
    }
}
