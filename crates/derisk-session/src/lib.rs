//! `derisk session`: the derisk shell running on
//! [`mcsapi_compositor`], with the derisk core apps from `derisk-apps`.
//!
//! The compositor (in the mcsapi workspace) owns the display, Wayland socket,
//! input and rendering. This module adapts [`Shell`] and [`ShellUi`] to its
//! [`compositor::Shell`] trait, opens the core apps as `derisk-gpui`
//! windows, serves the agent protocol against the live desktop, and locks
//! the screen.
//!
//! While locked the compositor is given no window placements and no focus,
//! so no client is drawn or receives input but `derisk-gpui lock`, which
//! asks PAM through `derisk auth` and is started again should it stop
//! before the screen is unlocked. The screen locks on derisk's own Lock action and,
//! with `--execute`, whenever logind asks this session to lock
//! (`loginctl lock-session`, `lock-sessions`).
//!
//! With `--execute` the session is also polkit's authentication agent
//! (`derisk_polkit`): a request dims the desktop under a dialog that
//! takes every key, so no window sees what is typed into it. It is also the
//! session's notification server (`derisk_notifications::notifications`): apps'
//! notifications show as cards in the top-right corner, which take the
//! pointer over them but never the keyboard or the focus. And it is the
//! screen saver (`derisk_screensaver`) apps ask to keep the screen on,
//! and shows the icons of apps that go on in the background
//! (`derisk_tray`).
//!
//! [`Shell`]: derisk_shell::shell::Shell
//! [`ShellUi`]: derisk_shell_ui::ui::ShellUi
//! [`compositor::Shell`]: mcsapi_compositor::Shell

mod access;
mod agent_line;
mod agent_socket;
mod app_menus;
mod apps;
mod ask;
mod asking;
mod awake;
mod background;
mod board;
mod caption;
mod captures;
mod cards;
mod chrome_bar;
mod compositor_shell;
mod cover;
mod desktop_bus;
mod dialogs;
mod dock;
mod drawing;
mod effects;
mod enhanced_assistance;
mod gpui;
mod guide;
mod hardware;
mod hung;
mod icons;
mod idle;
mod idle_watch;
mod indicators;
mod key;
mod keyboard;
mod launch;
mod layout_key;
mod lock;
mod lock_watch;
mod login;
mod machine_state;
mod monitors;
mod new;
mod notch;
mod options;
mod osd;
mod osk;
mod overlay;
mod painting;
mod pictures;
mod placing;
mod pointer;
mod power_modes;
mod privacy;
mod prompt;
mod ready;
mod refused;
mod registering;
mod requests;
mod sandbox;
mod searches;
mod session;
mod settings;
mod sheet;
mod stage;
mod system;
#[cfg(test)]
mod tests;
mod theme;
mod tick;
mod tour;
mod tray;
mod windows;

use std::sync::atomic::Ordering;

use agent_socket::{CONNECTIONS, SHELL, agent_socket};
use captures::Saved;
use derisk_actions::systemd;
use derisk_shell::{palette, widgets};
use hung::force_quit;
use lock_watch::LockWatch;
use mcsapi_compositor::{Compositor, Renderer};
use options::choice_needed;
use tracing::info;

use derisk_notifications::notifications::{self, Notified};

pub use options::{Options, parse_role};
pub use session::Session;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

impl Notified for Session {
    fn notifications_mut(&mut self) -> &mut notifications::Center {
        &mut self.notifications
    }
}

/// Runs the session until the window is closed.
///
/// # Errors
/// When the agent socket cannot be made, or the compositor cannot start or fails.
pub fn run(options: Options) -> Result {
    let mut session = Session::new(&options);
    let lock_path = session.login.path().map(str::to_owned);
    if options.execute {
        let _ = systemd::run(&systemd::stop_headless_agent_argv());
    }
    let (w, h) = options.size;
    let overlays = session.overlays();
    let bar = session.bar.app(overlays);
    let enhanced_assistance_app = session.enhanced_assistance.app();
    // The graphics card is the apps': the processor draws the desktop,
    // whatever the environment's `MCSAPI_RENDERER` says.
    let mut compositor = Compositor::new(session)
        .renderer(Renderer::Software)
        .title("derisk")
        .size(w, h)
        .bus_menus(options.execute)
        .gpui(bar)
        .enhanced_assistance_overlay(enhanced_assistance_app);
    // One remote for everything: each call to `remote()` replaces the
    // compositor's job channel, which would disconnect the earlier handles.
    let remote = compositor.remote();
    chrome_bar::Layer::attach(&remote);
    let answers = remote.clone();
    remote.run(move |session: &mut Session| {
        session.attach_overlays(&answers);
        session.start_hardware(answers);
    });
    let socket = agent_socket(options.socket, remote.clone())?;
    info!("agent protocol on {socket:?}");
    enhanced_assistance::Layer::attach(&remote, socket);
    // Ask derisk's language model runs its tools as an agent connection of
    // its own.
    {
        let conn = CONNECTIONS.fetch_add(1, Ordering::Relaxed);
        let for_model = remote.clone();
        remote.run(move |session: &mut Session| {
            session.asking = ask::Asking::start(for_model, conn);
        });
    }
    if options.execute {
        Session::serve_desktop(&remote);
    }
    let lock_watch = lock_path.map(|path| LockWatch::start(path, remote.clone()));
    for app in options.launch {
        compositor = compositor.launch(app);
    }
    if choice_needed() {
        remote.run(|session: &mut Session| {
            session.launch_action(derisk_apps::SETTINGS, "default-apps");
        });
    }
    for client in options.runtime {
        compositor = compositor.runtime(client);
    }
    let result = std::thread::scope(|scope| {
        // The palette's and the overview's plugins compile while the
        // session comes up, so neither's first opening waits for them.
        scope.spawn(palette::preload);
        scope.spawn(widgets::preload);
        compositor.run()
    });
    if let Some(watch) = lock_watch {
        watch.stop();
    }
    result?;
    systemd::notify_stopping();
    Ok(())
}
