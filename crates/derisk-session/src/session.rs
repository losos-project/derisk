//! What the session holds.

use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    sync::mpsc,
    time::Instant,
};

use derisk_actions::{
    action::Effect,
    keys::{Sequence, SuperTap},
    report::Reported,
};
use derisk_desktop::desktop::DesktopEntry;
use derisk_login::backlight::PasswordDim;
use derisk_settings_model::{Power, Privacy, Shortcuts};
use derisk_shell::{
    effects::SettingsWatch,
    privacy_display::PrivacyDisplay,
    shell::Shell,
    window_motion::{Shown, WindowMotion},
};
use derisk_shell_ui::{familiarity::Familiarity, ui::ShellUi, wallpaper::WallpaperPainter};
use mcsapi::WindowId;
use mcsapi_compositor::{Command, Keysym, Reserved, a11y::Subtree};

use super::{
    access::TreeQuery, apps::Index, ask, board, caption, captures::Saving, cards, chrome_bar,
    cover, dialogs::Choice, guide, hung::Hung, icons, idle_watch, lock, osk, painting::Polled,
    privacy::FacesWatch, prompt, ready::ReadyApps, sheet, skydive, stage,
};
use derisk_notifications::notifications;
use derisk_services::{
    box_search::BoxSearch, file_search::FileSearch, focus::Focus, machines::MachineDisplays, power,
};

/// The derisk shell as seen by the compositor.
pub struct Session {
    pub(crate) shell: Shell,
    pub(super) ui: ShellUi,
    pub(super) execute: bool,
    pub(super) wayland_display: String,
    pub(super) launches: u64,
    pub(super) commands: Vec<Command>,
    pub(super) super_tap: SuperTap,
    /// A multi-key shortcut typed so far (`Super+W`, waiting for `Left`).
    pub(super) sequence: Sequence,
    /// Keys whose press the shell took for a shortcut: their releases are
    /// the shell's too, so a window never sees a release without a press.
    pub(super) swallowed: Vec<Keysym>,
    pub(super) start: Instant,
    /// A power off, reboot or log out waiting for the screen to shut, and
    /// when it was carried out.
    pub(super) ending: Vec<Effect>,
    pub(super) ended: Option<Instant>,
    /// Windows opening, gliding and snapping, and where each is drawn this
    /// frame while it does.
    pub(super) window_motion: WindowMotion,
    /// The windows' motion's time: since the session started, sped up as
    /// the person gets used to the desktop, and its reading this frame.
    pub(super) motion_clock: derisk_motion::MotionClock,
    pub(super) motion_ms: f64,
    /// Time spent at the desktop, which sets how fast everything moves.
    pub(super) familiarity: Familiarity,
    pub(super) ready: ReadyApps,
    pub(super) shown: HashMap<WindowId, Shown>,
    /// What [`Shell::needs_frame`](mcsapi_compositor::Shell::needs_frame) last
    /// saw of the state [`tick`](mcsapi_compositor::Shell::tick) changes.
    pub(super) polled: Option<Polled>,
    /// [`tick`](mcsapi_compositor::Shell::tick) changed something the chrome
    /// shows that [`Polled`] does not hold.
    pub(super) redraw: bool,
    pub(super) last_tick: Option<Instant>,
    pub(super) last_sleep_check: Option<Instant>,
    pub(super) palette_open: bool,
    pub(super) index: Option<mpsc::Receiver<Index>>,
    pub(super) installed_rx: Option<mpsc::Receiver<Vec<DesktopEntry>>>,
    pub(super) core_apps: Vec<DesktopEntry>,
    pub(super) installed: Vec<DesktopEntry>,
    pub(super) settings: SettingsWatch,
    /// Where Ask derisk sends requests its rules don't follow, when it
    /// does; from Settings › Assistant.
    pub(super) model: Option<derisk_ipc::model::Config>,
    /// The language model's thread ([`ask`]), once the compositor runs.
    pub(super) asking: Option<ask::Asking>,
    /// Where the on-screen keyboard keeps the words it learned, and when it
    /// last wrote them.
    pub(super) words: Option<PathBuf>,
    pub(super) words_saved: Instant,
    /// Where finishing the tour is remembered, and whether this login has
    /// looked for that yet: once the startup animation ends, a login that
    /// has not seen the tour starts it.
    pub(super) tutorial_mark: Option<PathBuf>,
    pub(super) tutorial_checked: bool,
    /// The backlight, turned down while the lock screen or a polkit dialog
    /// has a password typed into it, and while the privacy display covers
    /// the screen at maximum protection.
    pub(super) password_dim: PasswordDim,
    /// The privacy display, and the face counter it runs while one of its
    /// conditions holds.
    pub(super) privacy_display: PrivacyDisplay,
    pub(super) faces: Option<FacesWatch>,
    /// Whether a focused text field brought the on-screen keyboard up, so
    /// leaving the field takes it down again; one the person opened stays.
    pub(super) keyboard_for_field: bool,
    pub(super) shortcuts: Shortcuts,
    pub(super) wallpaper: WallpaperPainter,
    pub(super) privacy: Privacy,
    pub(super) last_sweep: Option<Instant>,
    /// Request numbers for [`Command::Describe`] and [`Command::Capture`].
    pub(super) requests: u64,
    /// Agents waiting for the accessibility tree.
    pub(super) trees: HashMap<u64, (mpsc::Sender<String>, TreeQuery)>,
    /// Agents waiting for a screenshot, and whether they want it inline.
    pub(super) shots: HashMap<u64, skydive::Shot>,
    /// Captures the person asked for with Print, and the pictures being
    /// saved from them: where each landed and what was blacked out, or why
    /// not.
    pub(super) pictures: (Vec<u64>, Vec<Saving>),
    /// Screenshots being redacted (`privacy.redact_screenshots`): the
    /// capture each accessibility tree was asked for with, by the tree's
    /// request, and the hints it gave, by the capture's.
    pub(super) redact_trees: HashMap<u64, u64>,
    pub(super) redact_hints: HashMap<u64, Vec<derisk_redact::Hint>>,
    /// Accessibility nodes programs registered for their windows, with
    /// the agent connection that owns them.
    pub(super) registered: HashMap<WindowId, (u64, Subtree)>,
    /// Event lines to each agent connection that registered a tree or menus.
    pub(super) listeners: HashMap<u64, mpsc::Sender<String>>,
    /// Environment launched apps get from the published theme.
    pub(super) theme_env: Vec<(String, String)>,
    /// The icon and cursor themes last handed to GSettings and the
    /// activation environment ([`derisk_shell_ui::theme::icon_theme_argv`],
    /// [`derisk_shell_ui::theme::cursor_theme_argv`]).
    pub(super) synced_icons: Option<(String, String)>,
    /// The top bar GPUI draws inside the compositor.
    pub(super) bar: chrome_bar::Layer,
    pub(super) sheet: sheet::Layer,
    pub(super) cards: cards::Layer,
    pub(super) palette: prompt::Layer,
    pub(super) cover: cover::Layer,
    pub(super) caption: caption::Layer,
    pub(super) guide: guide::Layer,
    pub(super) osk: osk::Layer,
    pub(super) board: board::Layer,
    pub(super) icons: icons::Icons,
    pub(super) stage: stage::Layer,
    pub(super) skydive: skydive::Layer,
    /// The output's size, and the strips runtime panels cover in it.
    pub(super) output: (i32, i32),
    pub(super) reserved: Reserved,
    pub(super) lock: lock::Lock,
    /// Who the lock screen authenticates.
    pub(super) user: String,
    /// polkit's requests to authenticate, the first one shown.
    pub(super) polkit: Vec<derisk_polkit::Prompt>,
    /// Choices apps asked the person to make (`derisk choose`), the first
    /// one shown.
    pub(super) choices: Vec<Choice>,
    /// This logind session, from `XDG_SESSION_ID`.
    pub(super) session_id: Option<String>,
    /// Its logind object path, for the lock signal and the locked hint.
    pub(super) session_path: Option<String>,
    /// swayidle, telling the session when nobody uses it (see
    /// [`derisk_actions::idle`]), with the Power settings it was started for.
    pub(super) idle: Option<idle_watch::IdleWatch>,
    pub(super) power: Power,
    /// When swayidle was last started, so one that keeps exiting (or is
    /// not installed) is retried once a minute rather than every second.
    pub(super) idle_started: Option<Instant>,
    /// Whether a screen locker other than derisk's own (swaylock, through
    /// `ext_session_lock_v1`) has the session locked.
    pub(super) locked_elsewhere: bool,
    /// Virtual machines and the sockets their windows come in through.
    pub(super) machines: Option<MachineDisplays>,
    /// power-profiles-daemon's profiles, offered in the palette.
    pub(super) power_modes: power::PowerModes,
    /// Searches of the file index for the palette's typed text.
    pub(super) file_search: Option<FileSearch>,
    /// Searches of the LosOS boxes' files and Git for it.
    pub(super) box_search: Option<BoxSearch>,
    /// Apps' notifications, which `derisk_notifications::notifications` fills.
    pub(super) notifications: notifications::Center,
    /// The process behind each Wayland window, from its connection.
    pub(super) pids: HashMap<WindowId, u32>,
    /// GameMode, asked for focus mode by windows that want it.
    pub(super) focus: Option<Focus>,
    /// The windows that asked, so the last one of a process to close gives
    /// it up.
    pub(super) focused: HashSet<WindowId>,
    /// Windows that stopped answering the compositor's pings, oldest
    /// first; the first one not waited for has its card on screen.
    pub(super) hung: Vec<Hung>,
    /// The report on screen, while there is one.
    pub(super) report: Option<Reported>,
    /// Where reports go, once the reporter said at startup (see
    /// [`derisk_actions::report::probe`]).
    pub(super) reports_to: mpsc::Receiver<Option<String>>,
}
