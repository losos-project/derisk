//! What a view does on the Users page: each call reads or changes the
//! state, and the changes run as jobs.

use derisk_install::account;

use super::state::UsersUi;
use crate::users::{Accounts, NewPerson, Person, last_admin};

impl UsersUi {
    /// Reads the list when it is out of date and takes what the running job
    /// printed.
    pub fn update(&mut self) {
        if !self.loaded || self.stale {
            self.stale = false;
            self.load();
        }
        self.poll();
        self.check_password();
    }

    /// What the running job says, while one runs.
    #[must_use]
    pub fn busy(&self) -> Option<&str> {
        self.running.as_ref().map(crate::signin::Running::shown)
    }

    /// The last job's outcome and whether it failed.
    #[must_use]
    pub fn status(&self) -> Option<&(String, bool)> {
        self.status.as_ref()
    }

    /// Everyone with an account.
    #[must_use]
    pub fn people(&self) -> &[Person] {
        &self.people
    }

    /// Whether the person using Settings administers the machine.
    #[must_use]
    pub fn me_admin(&self) -> bool {
        self.people
            .iter()
            .any(|p| p.user_name == self.me && p.admin)
    }

    /// Whether `person` is the one using Settings.
    #[must_use]
    pub fn is_me(&self, person: &Person) -> bool {
        person.user_name == self.me
    }

    /// Whether `person`'s details are open.
    #[must_use]
    pub fn is_open(&self, person: &Person) -> bool {
        self.open.as_deref() == Some(person.user_name.as_str())
    }

    /// Whether Remove was pressed once and waits for the second.
    #[must_use]
    pub fn confirming(&self) -> bool {
        self.confirm_remove
    }

    /// Opens `person`'s details, or closes them if open.
    pub fn toggle(&mut self, person: &Person) {
        if self.is_open(person) {
            self.open = None;
        } else {
            self.open = Some(person.user_name.clone());
            self.real_name.clone_from(&person.real_name);
            self.stale = true;
        }
        self.confirm_remove = false;
    }

    /// Why `person` cannot be made standard or removed, if so.
    #[must_use]
    pub fn last_admin(&self, person: &Person) -> Option<&'static str> {
        last_admin(&self.people, person)
    }

    /// Renames `person` to `real_name`.
    pub fn rename(&mut self, person: &Person, real_name: &str) {
        let job = Accounts::here().rename(&person.user_name, &self.me, real_name);
        self.run(job);
    }

    /// Makes `person` an administrator or standard.
    pub fn set_admin(&mut self, person: &Person, admin: bool) {
        let job = Accounts::here().set_admin(person, &self.me, admin);
        self.run(job);
    }

    /// Asks "are you sure" before removing or signing out; the list is
    /// read again, as they may have signed in since.
    pub fn ask(&mut self) {
        self.confirm_remove = true;
        self.stale = true;
    }

    /// Takes back the question.
    pub fn keep(&mut self) {
        self.confirm_remove = false;
    }

    /// Removes `person`'s account.
    pub fn remove(&mut self, person: &Person) {
        self.run(Accounts::remove(&person.user_name));
    }

    /// Signs `person` out.
    pub fn sign_out(&mut self, person: &Person) {
        self.run(Accounts::sign_out(&person.user_name));
    }

    /// The person being added, while the form is open.
    #[must_use]
    pub fn adding(&self) -> Option<&NewPerson> {
        self.adding.as_ref()
    }

    /// The person being added, to change.
    pub fn adding_mut(&mut self) -> Option<&mut NewPerson> {
        self.adding.as_mut()
    }

    /// Opens the form.
    pub fn start_adding(&mut self) {
        self.adding = Some(NewPerson::default());
        self.checked = None;
        // The last change's outcome is not about this one.
        self.status = None;
    }

    /// Closes the form, forgetting what was typed.
    pub fn cancel_adding(&mut self) {
        if let Some(new) = &mut self.adding {
            new.wipe();
        }
        self.adding = None;
    }

    /// What is wrong with the person being added, in a sentence.
    #[must_use]
    pub fn problem(&self) -> Option<String> {
        let new = self.adding.as_ref()?;
        let taken = self.people.iter().map(|p| p.user_name.as_str());
        new.problem(taken).map(str::to_owned)
    }

    /// Makes the account being added.
    pub fn add(&mut self) {
        if self.problem().is_some() {
            return;
        }
        let Some(new) = &self.adding else {
            return;
        };
        let extra = account::device_groups(std::path::Path::new("/etc/group"));
        let job = Accounts::here().create(new, &extra);
        self.cancel_adding();
        self.run(job);
    }
}
