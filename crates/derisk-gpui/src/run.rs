//! Opening an app's window and keeping it on the desktop theme.

use std::time::Duration;

use gpui::{App, Bounds, Global, TitlebarOptions, WindowBounds, WindowOptions, px, size};
use mcsapi_components_gpui::Tokens;
use mcsapi_theme::Theme;

use crate::{Program, ThemeWatch};

/// The desktop theme the windows draw with, beside the component [`Tokens`]
/// derived from it: views read fonts from here.
pub struct DesktopTheme(pub Theme);

impl Global for DesktopTheme {}

pub(crate) fn install(theme: Theme, cx: &mut App) {
    Tokens::from_spec(&theme).install(cx);
    cx.set_global(DesktopTheme(theme));
    cx.refresh_windows();
}

/// What a program is asked to open besides its window.
#[derive(Clone, Debug, Default)]
pub struct Launch {
    /// A file or folder, for the programs that take one.
    pub path: Option<std::path::PathBuf>,
    /// A desktop action that is a page of the program (`apps`).
    pub action: Option<String>,
}

/// Runs the app `id` (one of the [`Program`]s) until its window closes.
///
/// # Errors
///
/// Returns an error for an unknown ID without opening anything.
pub fn run(id: &str) -> Result<(), String> {
    run_with(id, None)
}

/// [`run`] on a file, for the apps that open one (the Text Editor).
///
/// # Errors
///
/// Returns an error for an unknown ID without opening anything.
pub fn run_with(id: &str, path: Option<std::path::PathBuf>) -> Result<(), String> {
    run_launch(id, Launch { path, action: None })
}

/// [`run`] with everything the program can be asked to open.
///
/// # Errors
///
/// Returns an error for an unknown ID without opening anything.
pub fn run_launch(id: &str, launch: Launch) -> Result<(), String> {
    let Some(program) = Program::from_id(id) else {
        return Err(format!("no GPUI app {id}; known: {}", Program::list()));
    };
    gpui_platform::application()
        .with_assets(mcsapi_components_gpui::Assets::new())
        .run(move |cx: &mut App| {
            mcsapi_components_gpui::bind_text_input_keys(cx);
            let mut watch = ThemeWatch::default();
            install(watch.poll().unwrap_or_default(), cx);
            // Settings are a file; re-read it about once a second, like the
            // session does, so a theme change reaches running apps too.
            cx.spawn(async move |cx| {
                loop {
                    cx.background_executor().timer(Duration::from_secs(1)).await;
                    // The process ends with the app, so the loop needs no exit.
                    if let Some(theme) = watch.poll() {
                        cx.update(|cx| install(theme, cx));
                    }
                }
            })
            .detach();
            let title = program.title();
            let (width, height) = program.size();
            let bounds = Bounds::centered(None, size(px(width), px(height)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some(title.into()),
                    ..Default::default()
                }),
                // The compositor matches windows to apps (and their .desktop
                // files) by this.
                app_id: Some(program.id().to_owned()),
                ..Default::default()
            };
            let opened = program.open(options, launch.clone(), cx);
            if let Err(error) = opened {
                tracing::error!("opening the {title} window: {error}");
                cx.quit();
                return;
            }
            cx.on_window_closed(|cx, _| cx.quit()).detach();
            cx.activate(true);
        });
    Ok(())
}

impl Program {
    /// Opens this program's window with `options`, on what `launch` names
    /// for the programs that take it.
    fn open(self, options: WindowOptions, launch: Launch, cx: &mut App) -> gpui::Result<()> {
        use gpui::AppContext as _;

        use crate::{
            android::Android, calculator::Calculator, editor::Editor, files::Files,
            machines::Machines, monitor::Monitor,
        };
        let path = launch.path;
        match self {
            Self::Android => cx
                .open_window(options, |window, cx| {
                    let apps = launch.action.as_deref() == Some("apps");
                    cx.new(|cx| Android::new(apps, window, cx))
                })
                .map(drop),
            Self::Machines => cx
                .open_window(options, |window, cx| cx.new(|cx| Machines::new(window, cx)))
                .map(drop),
            Self::Editor => cx
                .open_window(options, |window, cx| {
                    cx.new(|cx| Editor::new(path, window, cx))
                })
                .map(drop),
            Self::Files => cx
                .open_window(options, |window, cx| {
                    cx.new(|cx| Files::new(path, window, cx))
                })
                .map(drop),
            Self::Monitor => cx
                .open_window(options, |window, cx| cx.new(|cx| Monitor::new(window, cx)))
                .map(drop),
            Self::Calculator => cx
                .open_window(options, |window, cx| {
                    cx.new(|cx| Calculator::new(window, cx))
                })
                .map(drop),
        }
    }
}
