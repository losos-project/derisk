//! Everything the setup's pages show, and what its buttons do.

use std::{path::Path, sync::Arc};

use crate::{
    Account, Applying, Choices, Layout, Step, Usual, password_age::PasswordAge, pwquality,
};
use derisk_install::{
    locale::{self, Keyboard, Language, Region},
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
        let layouts = Layout::installed();
        let saved = locale::saved_keyboard(Path::new(locale::X11_KEYBOARD_CONF));
        let first = saved.groups().into_iter().next();
        let zones = locale::installed_time_zones();
        let zone_now = locale::current_time_zone();
        let zone = zones.iter().position(|z| *z == zone_now);
        let mut setup = Self {
            step: Step::Language,
            dry_run,
            languages,
            language,
            layout: layouts
                .iter()
                .position(|layout| Some(layout.group()) == first),
            layouts,
            zones,
            zone,
            scroll: true,
            wifi: Arc::new(Wifi::start(!dry_run)),
            account: Account::default(),
            account_error: None,
            applying: None,
            quality: pwquality::Checker::load(),
            judged: Default::default(),
        };
        if saved.layout.is_empty() {
            setup.pick_usual_layout();
        }
        setup
    }

    /// Picks the language at `index`, and with it the layout it is typed in.
    /// Picking the same one again keeps the layout someone chose since.
    pub fn pick_language(&mut self, index: usize) {
        if self.language != Some(index) {
            self.language = Some(index);
            self.pick_usual_layout();
        }
    }

    fn pick_usual_layout(&mut self) {
        self.layout = Usual::among(&self.layouts).of(&self.region());
    }

    fn region(&self) -> Region {
        self.language
            .and_then(|i| self.languages.get(i))
            .map(|l| Region::of(&l.locale))
            .unwrap_or_default()
    }

    /// The layout picked.
    #[must_use]
    pub fn picked_layout(&self) -> Option<&Layout> {
        self.layout.and_then(|i| self.layouts.get(i))
    }

    pub(crate) fn choices(&self) -> Choices {
        let usual = Usual::among(&self.layouts);
        let groups: Vec<_> = self
            .picked_layout()
            .map(|picked| usual.typed(&self.region(), picked))
            .into_iter()
            .flatten()
            .map(Layout::group)
            .collect();
        Choices {
            locale: self
                .language
                .and_then(|i| self.languages.get(i))
                .map(|l| l.locale.clone())
                .unwrap_or_default(),
            keyboard: Keyboard::default().with_groups(&groups),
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
