//! A session before its compositor runs.

use std::{
    collections::{HashMap, HashSet},
    sync::mpsc,
    time::Instant,
};

use derisk_actions::{keys::Sequence, report, systemd};
use derisk_desktop::desktop::DesktopEntry;
use derisk_geom::geom::rect;
use derisk_keyboard::Predictor;
use derisk_login::backlight::PasswordDim;
use derisk_motion as animation;
use derisk_settings_model::{Shortcuts, familiarity};
use derisk_shell::{
    effects::SettingsWatch, privacy_display::PrivacyDisplay, shell::Shell,
    window_motion::WindowMotion,
};
use derisk_shell_ui::{familiarity::Familiarity, ui::ShellUi, wallpaper::WallpaperPainter};
use mcsapi_compositor::Reserved;

use super::{
    apps::{app_index, core_desktop_entries, installed_apps, palette_apps, palette_groups},
    awake::Awake,
    board, caption, cards, chrome_bar, cover, enhanced_assistance, guide, icons, keyboard, lock,
    options::Options,
    osd, osk, prompt,
    ready::ReadyApps,
    session::Session,
    sheet, stage,
    tour::Tour,
    tray::Tray,
};
use derisk_dm::pam;
use derisk_notifications::notifications;
use derisk_services::{
    box_search::BoxSearch, file_search::FileSearch, focus::Focus, machines::MachineDisplays, power,
};

impl Session {
    pub(super) fn new(options: &Options) -> Self {
        let settings = SettingsWatch::new(derisk_settings_model::default_path());
        let whole = rect(0, 0, options.size.0, options.size.1);
        let mut shell = Shell::new(whole, settings.touchscreen());
        let mut ui = ShellUi::new(&shell, options.reduced_motion);
        let core_apps = core_desktop_entries();
        let installed = installed_apps();
        // The keyboard predicts app names too, below words the person used.
        let osk = osk::Layer::new(core_apps.iter().chain(&installed));
        Self::offer(&mut ui, &core_apps, &installed);
        let (logind_id, logind_path) = Self::logind_session(options.execute);
        shell.apps = app_index(&core_apps, &installed);
        Self {
            shell,
            ui,
            execute: options.execute,
            wayland_display: String::new(),
            launches: 0,
            commands: Vec::new(),
            sequence: Sequence::default(),
            start: Instant::now(),
            ending: Vec::new(),
            ended: None,
            window_motion: WindowMotion::default(),
            motion_clock: animation::MotionClock::default(),
            motion_ms: 0.0,
            familiarity: Familiarity::open(familiarity::default_path()),
            ready: ReadyApps::new(),
            shown: HashMap::new(),
            polled: None,
            redraw: true,
            last_tick: None,
            last_sleep_check: None,
            index: None,
            installed_rx: None,
            core_apps,
            installed,
            settings,
            model: None,
            asking: None,
            words: Predictor::default_path(),
            tour: Tour::default(),
            password_dim: PasswordDim::system(),
            privacy_display: PrivacyDisplay::default(),
            faces: None,
            words_saved: Instant::now(),
            shortcuts: Shortcuts::default(),
            wallpaper: WallpaperPainter::default(),
            privacy: derisk_settings_model::Settings::default().privacy,
            last_sweep: None,
            requests: 0,
            trees: HashMap::new(),
            shots: HashMap::new(),
            pictures: (Vec::new(), Vec::new()),
            redact_trees: HashMap::new(),
            redact_hints: HashMap::new(),
            registered: HashMap::new(),
            listeners: HashMap::new(),
            theme_env: Vec::new(),
            synced_theme: Vec::new(),
            bar: chrome_bar::Layer::default(),
            sheet: sheet::Layer::default(),
            cards: cards::Layer::default(),
            palette: prompt::Layer::default(),
            cover: cover::Layer::default(),
            caption: caption::Layer::default(),
            guide: guide::Layer::default(),
            osk,
            osd: osd::Layer::default(),
            board: board::Layer::default(),
            icons: icons::Icons::default(),
            stage: stage::Layer::default(),
            enhanced_assistance: enhanced_assistance::Layer::default(),
            output: options.size,
            reserved: Reserved::default(),
            keyboard: keyboard::Layer::new(),
            lock: lock::Lock::default(),
            user: Self::user_name(),
            polkit: Vec::new(),
            choices: Vec::new(),
            logind_id,
            logind_path,
            idle: None,
            awake: Awake::default(),
            power: derisk_settings_model::Settings::default().power,
            idle_started: None,
            locked_elsewhere: false,
            machines: MachineDisplays::start(),
            power_modes: power::PowerModes::default(),
            file_search: FileSearch::start(),
            box_search: BoxSearch::start(),
            notifications: notifications::Center::default(),
            tray: Tray::default(),
            app_menus: None,
            pids: HashMap::new(),
            focus: Focus::start(),
            focused: HashSet::new(),
            hung: Vec::new(),
            report: None,
            reports_to: Self::probe_reports(),
        }
    }

    /// Lists the apps in the command palette.
    fn offer(ui: &mut ShellUi, core_apps: &[DesktopEntry], installed: &[DesktopEntry]) {
        ui.palette.apps = palette_apps(core_apps, installed, false);
        ui.palette.groups = palette_groups(core_apps, installed);
    }

    /// The id of this logind session, and its object path when the session
    /// carries out what it says.
    fn logind_session(execute: bool) -> (Option<String>, Option<String>) {
        let id = systemd::session_id();
        let path = id
            .as_deref()
            .filter(|_| execute)
            .and_then(systemd::session_path);
        (id, path)
    }

    /// Who is logged in, for the lock screen to check the password of.
    fn user_name() -> String {
        pam::current_user()
            .or_else(|| std::env::var("USER").ok())
            .unwrap_or_default()
    }

    /// Asks where reports go. The reporter answers at once, but it is a process
    /// to start: not on the way to the first frame.
    fn probe_reports() -> mpsc::Receiver<Option<String>> {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(report::probe(&report::command()));
        });
        rx
    }
}
