//! Everything the setup's pages show, and what its buttons do.

use std::{path::Path, sync::Arc};

use crate::{Account, Applying, Choices, Step, password_age::PasswordAge, pwquality};
use derisk_install::{
    locale::{self, Language, Layout},
    wifi::Wifi,
};

/// The setup: the page, the choices made on each, and the account.
pub struct Setup {
    /// The page shown.
    pub step: Step,
    /// Whether nothing is to be run or saved.
    pub dry_run: bool,
    /// The installed languages.
    pub languages: Vec<Language>,
    /// The one picked.
    pub language: Option<usize>,
    /// The keyboard layouts.
    pub layouts: Vec<Layout>,
    /// The one picked.
    pub layout: Option<usize>,
    /// The time zones.
    pub zones: Vec<String>,
    /// The one picked.
    pub zone: Option<usize>,
    /// Bring the current choice into view the first time a list shows.
    pub scroll: bool,
    /// Networks, for the Network page.
    pub wifi: Arc<Wifi>,
    /// The first account, as typed.
    pub account: Account,
    /// Why the last attempt failed, to show again on the account page.
    pub account_error: Option<String>,
    /// The commands, once started.
    pub applying: Option<Applying>,
    quality: Option<pwquality::Checker>,
    judged: (String, String),
}

impl Setup {
    /// A setup on its first page, with the system's own choices picked.
    #[must_use]
    pub fn new(dry_run: bool) -> Self {
        let languages = locale::installed_languages();
        let current = std::env::var("LANG").unwrap_or_default();
        let language = languages
            .iter()
            .position(|l| l.locale == current)
            .or_else(|| languages.iter().position(|l| l.locale.starts_with("en_US")));
        let layouts = locale::installed_layouts();
        let saved = locale::saved_keyboard(Path::new(locale::X11_KEYBOARD_CONF));
        let wanted = if saved.layout.is_empty() {
            "us".to_owned()
        } else {
            saved.layout
        };
        let layout = layouts.iter().position(|l| l.name == wanted);
        let zones = locale::installed_time_zones();
        let zone_now = locale::current_time_zone();
        let zone = zones.iter().position(|z| *z == zone_now);
        Self {
            step: Step::Language,
            dry_run,
            languages,
            language,
            layouts,
            layout,
            zones,
            zone,
            scroll: true,
            wifi: Arc::new(Wifi::start(!dry_run)),
            account: Account::default(),
            account_error: None,
            applying: None,
            quality: pwquality::Checker::load(),
            judged: Default::default(),
        }
    }

    pub(crate) fn choices(&self) -> Choices {
        Choices {
            locale: self
                .language
                .and_then(|i| self.languages.get(i))
                .map(|l| l.locale.clone())
                .unwrap_or_default(),
            layout: self
                .layout
                .and_then(|i| self.layouts.get(i))
                .map(|l| l.name.clone())
                .unwrap_or_default(),
            time_zone: self
                .zone
                .and_then(|i| self.zones.get(i))
                .cloned()
                .unwrap_or_default(),
            account: self.account.clone(),
            password_age: PasswordAge::system(),
            groups: derisk_install::account::device_groups(Path::new("/etc/group")),
        }
    }

    /// Moves to `step`.
    pub fn go(&mut self, step: Step) {
        self.step = step;
        self.scroll = true;
    }

    /// Asks homed's quality check about the password whenever it or the
    /// user name (which the check compares it with) changed.
    pub fn judge_password(&mut self) {
        let Some(quality) = &self.quality else {
            return;
        };
        let account = &self.account;
        if self.judged.0 == account.password && self.judged.1 == account.user_name {
            return;
        }
        self.judged = (account.password.clone(), account.user_name.clone());
        self.account.weakness = (!account.password.is_empty())
            .then(|| quality.weakness(&account.password, &account.user_name))
            .flatten()
            .map(|why| derisk_install::account::sentence(&why));
    }
}
