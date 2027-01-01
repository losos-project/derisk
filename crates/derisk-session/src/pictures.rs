//! The screenshots a person took: saying where each landed, and opening it.

use derisk_words::t;
use std::{fmt::Write as _, path::Path, sync::mpsc, time::Instant};

use derisk_actions::action::Effect;
use derisk_branding::Branding;
use derisk_shell::notification_stack::{DEFAULT_ACTION, Incoming};

use super::{Saved, Session};

impl Session {
    /// Tells the person where each screenshot they took landed. Its card, and
    /// the button on it, open it.
    pub(super) fn poll_pictures(&mut self) {
        let mut saved = Vec::new();
        self.pictures.1.retain(|rx| match rx.try_recv() {
            Ok(result) => {
                saved.push(result);
                false
            }
            Err(mpsc::TryRecvError::Empty) => true,
            Err(mpsc::TryRecvError::Disconnected) => false,
        });
        for result in saved {
            let incoming = Self::picture_card(&result);
            let id = self.notifications.notify(incoming, Instant::now());
            let stack = self.notifications.stack();
            // The ones whose cards are gone cannot be opened from them.
            self.cards
                .pictures
                .retain(|(id, _)| stack.get(*id).is_some());
            if let Ok((path, _)) = result {
                self.cards.pictures.push((id, path));
            }
        }
    }

    /// Opens the screenshot that notification `id` is about, if it is about
    /// one, in the app the person has pictures open in.
    pub(super) fn open_picture(&mut self, id: u32) {
        let pictures = &mut self.cards.pictures;
        let Some(at) = pictures.iter().position(|(card, _)| *card == id) else {
            return;
        };
        let path = pictures.swap_remove(at).1.to_string_lossy().into_owned();
        self.perform(vec![Effect::Open { path }]);
    }

    /// The notification that says how saving a screenshot went.
    fn picture_card(result: &Result<Saved, String>) -> Incoming {
        let card = |summary: &str, body, actions: &[&str]| Incoming {
            app_name: Branding::system().name().into(),
            summary: summary.into(),
            body,
            actions: actions.iter().map(|&action| action.to_owned()).collect(),
            expire_timeout: -1,
            ..Incoming::default()
        };
        match result {
            Ok((path, report)) => card(
                t!("Screenshot saved"),
                Self::picture_note(path, report.as_ref()),
                &[DEFAULT_ACTION, t!("Open"), "open", t!("Open")],
            ),
            Err(error) => card(t!("Couldn't save the screenshot"), error.clone(), &[]),
        }
    }

    /// Where the screenshot is, and what was blacked out in it. It warns when
    /// the text could not be read, since then only what the desktop itself
    /// knew about was.
    fn picture_note(path: &Path, report: Option<&derisk_redact::Report>) -> String {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let mut note = t!("In Pictures/Screenshots as %{name}.", name);
        let Some(report) = report else {
            return note;
        };
        if let Some(summary) = report.summary() {
            // Writing to a String cannot fail.
            let _ = write!(note, " {}", t!("Blacked out %{summary}.", summary));
        }
        if report.unread.is_some() {
            note.push(' ');
            note.push_str(t!(
                "Its text couldn't be read, so only password fields and password managers \
                 were blacked out: check it before you share it."
            ));
        }
        note
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use derisk_shell::notification_stack::{DEFAULT_ACTION, Invoked, Stack};

    use super::Session;

    #[test]
    fn only_a_saved_screenshot_opens() {
        let mut stack = Stack::default();
        let path = "/home/a/Pictures/Screenshots/Screenshot 1.png".into();
        let card = Session::picture_card(&Ok((path, None)));
        assert_eq!(card.body, "In Pictures/Screenshots as Screenshot 1.png.");
        for key in [DEFAULT_ACTION, "open"] {
            let id = stack.notify(card.clone(), Instant::now());
            assert_eq!(stack.invoke(id, key), Some(Invoked::Closed), "{key}");
        }
        let failed = Session::picture_card(&Err("the disk is full".into()));
        let id = stack.notify(failed, Instant::now());
        assert_eq!(stack.invoke(id, DEFAULT_ACTION), None);
    }
}
