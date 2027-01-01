//! The keyboard layouts: systemd-localed's, which the login screen, the lock
//! screen and every session type in. Saving them asks for an administrator.

use std::{path::Path, sync::mpsc};

use derisk_install::locale::{Group, Keyboard, X11_KEYBOARD_CONF, saved_keyboard};

use crate::admin::Program;

/// What the page knows of them.
#[derive(Debug)]
pub struct KeyboardUi {
    saved: Keyboard,
    saving: Option<mpsc::Receiver<Result<String, String>>>,
    error: Option<String>,
}

impl Default for KeyboardUi {
    fn default() -> Self {
        Self::of(Self::read())
    }
}

impl KeyboardUi {
    fn read() -> Keyboard {
        saved_keyboard(Path::new(X11_KEYBOARD_CONF))
    }

    fn of(saved: Keyboard) -> Self {
        Self {
            saved,
            saving: None,
            error: None,
        }
    }

    /// The layouts, the one a session starts in first.
    #[must_use]
    pub fn groups(&self) -> Vec<Group> {
        let saved = self.saved.groups();
        if saved.is_empty() {
            // What xkbcommon types then.
            return vec![("us".into(), String::new())];
        }
        saved
    }

    /// Whether Caps Lock switches them.
    #[must_use]
    pub fn caps_switches(&self) -> bool {
        self.saved.caps_switches()
    }

    /// Whether `group` can be one more.
    #[must_use]
    pub fn takes(&self, group: &Group) -> bool {
        self.has_room() && !self.groups().contains(group)
    }

    /// Whether there is room for one more.
    #[must_use]
    pub fn has_room(&self) -> bool {
        self.groups().len() < Keyboard::most()
    }

    /// Whether they are being saved.
    #[must_use]
    pub fn saving(&self) -> bool {
        self.saving.is_some()
    }

    /// Why they were not saved.
    #[must_use]
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    /// Saves `group` as the last one.
    pub fn add(&mut self, group: Group) {
        if self.takes(&group) {
            self.save(&self.with(Some(group), None));
        }
    }

    /// Saves them without the one at `index`.
    pub fn remove(&mut self, index: usize) {
        if self.groups().len() > 1 {
            self.save(&self.with(None, Some(index)));
        }
    }

    fn with(&self, one_more: Option<Group>, without: Option<usize>) -> Keyboard {
        let groups = self.groups().into_iter().enumerate();
        let kept = groups.filter(|(i, _)| Some(*i) != without);
        let groups: Vec<Group> = kept.map(|(_, group)| group).chain(one_more).collect();
        self.saved.clone().with_groups(&groups)
    }

    fn save(&mut self, keyboard: &Keyboard) {
        let (tx, rx) = mpsc::channel();
        let argv = keyboard.save_argv();
        derisk_sys::thread::detach(move || {
            let _ = tx.send(Program::stdout(&argv));
        });
        self.error = None;
        self.saving = Some(rx);
    }

    /// Takes the answer once there is one, and reads what is saved now.
    pub fn poll(&mut self) {
        if let Some(Ok(done)) = self.saving.as_ref().map(mpsc::Receiver::try_recv) {
            self.error = done.err();
            self.saving = None;
        }
        if self.saving.is_none() {
            self.saved = Self::read();
        }
    }
}

#[cfg(test)]
mod tests;
