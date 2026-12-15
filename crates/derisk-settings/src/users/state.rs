//! The Users page's state: who has an account, the job running and the
//! person being added.

use std::process::{Command, Stdio};

use derisk_install::account;

use super::{ADMIN_GROUP, NewPerson, PASSWORD_CHECK, Person, group_members, parse_people};
use crate::signin::{self, Job, Running};

/// The page's state.
#[derive(Debug, Default)]
pub struct UsersUi {
    pub(crate) loaded: bool,
    /// Read the list again before the next frame: someone may have signed
    /// in or out since, which decides whether they can be removed.
    pub(crate) stale: bool,
    /// Who is using Settings.
    pub(crate) me: String,
    pub(crate) people: Vec<Person>,
    /// The person whose details are open, by user name.
    pub(crate) open: Option<String>,
    /// Their full name as typed.
    pub(crate) real_name: String,
    /// Whether "Remove" was pressed once, waiting for the second press.
    pub(crate) confirm_remove: bool,
    /// The add form, while it is open.
    pub(crate) adding: Option<NewPerson>,
    /// The password the quality check last judged, so it runs once per
    /// change rather than every frame.
    pub(crate) checked: Option<(String, String)>,
    pub(crate) running: Option<Running>,
    pub(crate) status: Option<(String, bool)>,
}

impl UsersUi {
    /// Reads who has an account; again after each change.
    pub(crate) fn load(&mut self) {
        self.loaded = true;
        self.me = derisk_sys::env::var("USER").unwrap_or_default();
        let json = Command::new("userdbctl")
            .args([
                "user",
                "--disposition=regular",
                "--json=short",
                "--no-pager",
            ])
            .stderr(Stdio::null())
            .output()
            .map(|out| String::from_utf8_lossy(&out.stdout).into_owned())
            .unwrap_or_default();
        let groups = derisk_sys::fs::read_to_string("/etc/group").unwrap_or_default();
        let wheel: Vec<String> = group_members(&groups, ADMIN_GROUP)
            .map(str::to_owned)
            .collect();
        self.people = parse_people(&json, &wheel);
    }

    pub(crate) fn run(&mut self, job: Job) {
        self.status = None;
        self.confirm_remove = false;
        self.running = Some(signin::spawn(job));
    }

    pub(crate) fn poll(&mut self) {
        let Some(running) = &mut self.running else {
            return;
        };
        if let Some(result) = running.poll() {
            self.status = Some(result);
            self.running = None;
            self.load();
        }
    }

    /// Asks the quality check about the new password when it changed.
    pub(crate) fn check_password(&mut self) {
        let Some(new) = &mut self.adding else {
            return;
        };
        let key = (new.password.clone(), new.user_name.clone());
        if self.checked.as_ref() == Some(&key) {
            return;
        }
        new.weakness = PASSWORD_CHECK
            .get()
            .filter(|_| !new.password.is_empty())
            .and_then(|check| check(&new.password, &new.user_name))
            .map(|why| account::sentence(&why));
        if let Some((old, _)) = &mut self.checked {
            signin::wipe(old);
        }
        self.checked = Some(key);
    }
}
