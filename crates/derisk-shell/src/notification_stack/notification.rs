//! A notification as an app sends it, as the shell holds it, and how it ends.

use std::time::{Duration, Instant};

use super::hints::{Hints, Urgency};

/// How long a notification that leaves it to the server (`expire_timeout`
/// of -1) stays: long enough to read a summary and a line or two of body,
/// short enough that a few in a row do not pile up. GNOME and dunst use 4
/// to 10 seconds; 5 is in the middle, and what the shell's own toasts use.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(5);

/// How much of a summary or body is kept, in bytes. A card shows a few
/// lines of either; laying out megabytes an app sent every frame would
/// stall the desktop.
pub const MAX_TEXT: usize = 4096;

/// `text` cut to [`MAX_TEXT`] bytes, at a character's edge.
pub(super) fn capped(mut text: String) -> String {
    if text.len() > MAX_TEXT {
        let mut end = MAX_TEXT;
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        text.truncate(end);
    }
    text
}

/// The action key the spec reserves for clicking the notification itself.
pub const DEFAULT_ACTION: &str = "default";

/// A `Notify` call's arguments, hints already read.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Incoming {
    /// The sending app's name, possibly empty.
    pub app_name: String,
    /// The notification this one updates, or 0 for a new one.
    pub replaces_id: u32,
    /// An icon name or `file://` URI, possibly empty.
    pub app_icon: String,
    /// The one-line summary.
    pub summary: String,
    /// The body, plain text (the server does not offer `body-markup`).
    pub body: String,
    /// Action keys and labels, alternating, as the spec sends them.
    pub actions: Vec<String>,
    /// The hints.
    pub hints: Hints,
    /// Milliseconds until it expires: -1 for the server's default, 0 for
    /// never.
    pub expire_timeout: i32,
}

/// A button on a notification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Action {
    /// What `ActionInvoked` sends back.
    pub key: String,
    /// What the button reads.
    pub label: String,
}

/// A notification the shell holds.
#[derive(Clone, Debug, PartialEq)]
pub struct Notification {
    /// Its id, from 1, never reused in a session.
    pub id: u32,
    /// Who sent it.
    pub app_name: String,
    /// The app's icon, as sent.
    pub app_icon: String,
    /// The summary.
    pub summary: String,
    /// The body.
    pub body: String,
    /// The buttons, in the order sent; the `default` action is not one.
    pub actions: Vec<Action>,
    /// Whether it has a `default` action, invoked by clicking the card.
    pub default_action: bool,
    /// The hints it was sent with.
    pub hints: Hints,
    /// How long its card stays.
    pub stay: Stay,
}

/// How long a notification's card stays on screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stay {
    /// Until then.
    Until(Instant),
    /// Until the person or the app closes it.
    Open,
    /// Its time ran out: only the notification centre has it.
    Past,
}

impl Stay {
    /// When the card leaves the screen by itself.
    #[must_use]
    pub fn until(self) -> Option<Instant> {
        match self {
            Self::Until(at) => Some(at),
            Self::Open | Self::Past => None,
        }
    }
}

impl Notification {
    /// Whether it stays until the app closes it or the person dismisses it.
    #[must_use]
    pub fn persistent(&self) -> bool {
        self.stay.until().is_none()
    }

    /// Whether its card is drawn. Do not disturb hides banners that would
    /// go away by themselves, but not persistent ones: a download's
    /// progress or a critical warning is something the person is waiting
    /// on, or must see. One whose time ran out has none.
    #[must_use]
    pub fn banner(&self, do_not_disturb: bool) -> bool {
        self.stay != Stay::Past && (!do_not_disturb || self.persistent())
    }
}

/// Why a notification closed, as `NotificationClosed` reports it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Reason {
    /// 1: its time ran out.
    Expired = 1,
    /// 2: the person dismissed it (or invoked an action of a notification
    /// that is not resident).
    Dismissed = 2,
    /// 3: the app called `CloseNotification`.
    Closed = 3,
}

impl Reason {
    /// The spec's number for it.
    #[must_use]
    pub fn code(self) -> u32 {
        self as u32
    }
}

/// What invoking an action did.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Invoked {
    /// The notification is resident and stays.
    Kept,
    /// It closed, for [`Reason::Dismissed`].
    Closed,
}

/// When a notification sent with `timeout` and `hints` at `now` expires.
#[must_use]
pub fn expiry(timeout: i32, hints: &Hints, now: Instant) -> Option<Instant> {
    if hints.urgency == Urgency::Critical {
        return None;
    }
    match timeout {
        0 if !hints.transient => None,
        ms if ms > 0 => Some(now + Duration::from_millis(ms.unsigned_abs().into())),
        // -1, the spec's "server default", and any other negative number,
        // which the spec leaves undefined; and a transient one with 0.
        _ => Some(now + DEFAULT_TIMEOUT),
    }
}

/// The spec's flat `[key, label, key, label, …]` as buttons, and whether
/// a `default` action is among them. A key without a label (an odd count)
/// is dropped; an empty label reads as its key, so the button is not blank.
pub(super) fn actions(flat: &[String]) -> (Vec<Action>, bool) {
    let mut default = false;
    let (pairs, _odd) = flat.as_chunks::<2>();
    let buttons = pairs
        .iter()
        .filter_map(|[key, label]| {
            if key == DEFAULT_ACTION {
                default = true;
                return None;
            }
            let label = if label.is_empty() { key } else { label };
            Some(Action {
                key: key.clone(),
                label: label.clone(),
            })
        })
        .collect();
    (buttons, default)
}
