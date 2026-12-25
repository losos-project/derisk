//! The privacy display: Samsung's of the same name, done in software.
//!
//! Samsung's turns on under conditions the user picks (while chosen apps
//! are open, while a PIN or password is entered, over notification pop-ups)
//! and then narrows the panel's viewing angle; its maximum protection also
//! dims the screen. A PC's panel cannot narrow its angle, so here the same
//! conditions start the camera instead, and the protected part of the
//! screen is covered only while someone else is looking at it:
//!
//! - [`protected`] says which part a condition protects now: the whole
//!   screen for a password or a chosen app, the pop-ups alone for a
//!   notification.
//! - While it says any, the session runs `derisk-faces watch`, which counts
//!   the faces in a few small camera frames a second and prints each count
//!   ([`Report`]). It stops as soon as no condition holds, so the camera is
//!   on only then; frames never leave that process's memory.
//! - [`Onlooker`] turns the counts into "someone else is looking": a second
//!   face in two searches in a row, gone again after [`CLEAR_AFTER`] without
//!   one, so a passer-by flickering in and out of view does not flash the
//!   cover.
//! - [`PrivacyDisplay::update`] puts it together into what to cover, which
//!   the shell draws as an opaque sheet with a line saying why and a "Show
//!   anyway" button that holds until the condition ends.
//!
//! Off unless the user turns it on in Settings, on the Privacy page.

use std::time::Instant;

use derisk_settings_model::PrivacyDisplay as Prefs;

mod onlooker;

pub use onlooker::{CLEAR_AFTER, ONLOOKER_SEARCHES, Onlooker, Report};

/// The helper that counts faces, and how it is run.
pub const HELPER: [&str; 2] = ["derisk-faces", "watch"];

/// What a condition protects.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Area {
    /// The whole screen.
    Screen,
    /// The notification pop-ups on screen, and nothing else.
    Notifications,
}

/// What is on screen, for the conditions.
#[derive(Clone, Copy, Debug, Default)]
pub struct Situation<'a> {
    /// A password is asked for: the lock screen, or a polkit dialog.
    pub password: bool,
    /// The focused window's app ID.
    pub focused_app: Option<&'a str>,
    /// A notification pop-up is on screen.
    pub notifications: bool,
}

/// The app ID a desktop file ID names: without `.desktop`.
fn app(id: &str) -> &str {
    id.strip_suffix(".desktop").unwrap_or(id)
}

/// What `prefs` protects in `now`, if anything: the screen wins over the
/// pop-ups, since it covers them too.
#[must_use]
pub fn protected(prefs: &Prefs, now: &Situation<'_>) -> Option<Area> {
    if !prefs.enabled {
        return None;
    }
    let chosen = now
        .focused_app
        .is_some_and(|focused| prefs.apps.iter().any(|a| app(a) == app(focused)));
    if (prefs.when.passwords && now.password) || chosen {
        Some(Area::Screen)
    } else if prefs.when.notifications && now.notifications {
        Some(Area::Notifications)
    } else {
        None
    }
}

/// What the privacy display wants this frame.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Frame {
    /// Run the camera's helper.
    pub camera: bool,
    /// Cover this.
    pub cover: Option<Area>,
    /// Turn the backlight down too (maximum protection while covered).
    pub dim: bool,
}

/// The privacy display's state across frames.
#[derive(Debug, Default)]
pub struct PrivacyDisplay {
    onlooker: Onlooker,
    /// "Show anyway" was pressed; it holds until no condition does.
    shown_anyway: bool,
    /// The helper found no camera, or stopped; it is not started again
    /// until no condition holds.
    camera_gone: bool,
    area: Option<Area>,
}

impl PrivacyDisplay {
    /// Takes a line the helper printed.
    pub fn report(&mut self, report: Report, now: Instant) {
        match report {
            Report::Faces(n) => self.onlooker.faces(n, now),
            Report::NoCamera => self.camera_gone = true,
        }
    }

    /// The helper exited.
    pub fn camera_stopped(&mut self) {
        self.camera_gone = true;
    }

    /// Uncovers until the condition ends.
    pub fn show_anyway(&mut self) {
        self.shown_anyway = true;
    }

    /// What to do this frame, with `prefs` and what `now` has on screen.
    pub fn update(&mut self, prefs: &Prefs, situation: &Situation<'_>, now: Instant) -> Frame {
        let area = protected(prefs, situation);
        if area.is_none() {
            // Nothing to protect: forget everything, so the next condition
            // starts afresh with the camera off until then.
            *self = Self::default();
            return Frame::default();
        }
        self.area = area;
        // A pop-up is on screen from its first frame, before the camera
        // has had a look: it stays hidden until a search says nobody else
        // is there. The whole screen is not covered on a guess, which
        // would flash the cover at every lock.
        let unsure =
            area == Some(Area::Notifications) && !self.camera_gone && self.onlooker.unsure();
        let cover = ((self.onlooker.looking(now) || unsure) && !self.shown_anyway)
            .then_some(area)
            .flatten();
        Frame {
            camera: !self.camera_gone,
            cover,
            dim: cover.is_some() && prefs.maximum,
        }
    }
}
