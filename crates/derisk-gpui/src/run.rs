//! Opening an app's window and keeping it on the desktop theme.

use std::time::Duration;

use crate::{Program, ThemeWatch, theme::install};
use gpui::{App, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size};

/// Runs the app `id` (one of the [`Program`]s) until its window closes.
///
/// # Errors
///
/// Returns an error for an unknown ID without opening anything.
pub fn run(id: &str) -> Result<(), String> {
    run_with(id, None)
}

/// [`run`] on a file, for the apps that open one (the Text Editor), or on a
/// page's action name for the apps that take one (Settings).
///
/// # Errors
///
/// Returns an error for an unknown ID without opening anything.
pub fn run_with(id: &str, path: Option<std::path::PathBuf>) -> Result<(), String> {
    let Some(program) = Program::from_id(id) else {
        return Err(format!("no GPUI app {id}; known: {}", Program::list()));
    };
    launch(
        program.id(),
        program.title(),
        program.size(),
        move |options, cx| program.open(options, path, cx),
    );
    Ok(())
}

/// Runs `view`, built by `build`, as the app `id` in a window of `title`
/// and `size` until it closes. This is how an app that lives in another
/// crate (the Agent) gets the same theme, fonts and window handling as the
/// [`Program`]s.
pub fn run_view<V: gpui::Render + 'static>(
    id: &str,
    title: &str,
    size: (f32, f32),
    build: impl FnOnce(&mut gpui::Window, &mut gpui::Context<V>) -> V + 'static,
) {
    launch(id, title, size, move |options, cx| {
        use gpui::AppContext as _;
        cx.open_window(options, |window, cx| cx.new(|cx| build(window, cx)))
            .map(drop)
    });
}

/// Starts the application, opens the window `open` makes with the desktop
/// theme following Settings, and returns when the window closes.
fn launch(
    id: &str,
    title: &str,
    (width, height): (f32, f32),
    open: impl FnOnce(WindowOptions, &mut App) -> gpui::Result<()> + 'static,
) {
    let (id, title) = (id.to_owned(), title.to_owned());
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
            let bounds = Bounds::centered(None, size(px(width), px(height)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some(title.clone().into()),
                    ..Default::default()
                }),
                // The compositor matches windows to apps (and their .desktop
                // files) by this.
                app_id: Some(id),
                ..Default::default()
            };
            if let Err(error) = open(options, cx) {
                tracing::error!("opening the {title} window: {error}");
                cx.quit();
                return;
            }
            cx.on_window_closed(|cx, _| cx.quit()).detach();
            cx.activate(true);
        });
}

impl Program {
    /// Opens this program's window with `options`, on `path` for the
    /// programs that take one.
    fn open(
        self,
        options: WindowOptions,
        path: Option<std::path::PathBuf>,
        cx: &mut App,
    ) -> gpui::Result<()> {
        use gpui::AppContext as _;

        use crate::{
            android::Android, calculator::Calculator, editor::Editor, files::Files,
            machines::Machines, monitor::Monitor, settings::SettingsWindow, store::Store,
        };
        match self {
            Self::Android => {
                let apps = path.as_deref().and_then(std::path::Path::to_str) == Some("apps");
                cx.open_window(options, |window, cx| {
                    cx.new(|cx| Android::new(apps, window, cx))
                })
                .map(drop)
            }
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
            Self::Settings => {
                let action = path.as_deref().and_then(std::path::Path::to_str);
                cx.open_window(options, |window, cx| {
                    cx.new(|cx| SettingsWindow::new(action, window, cx))
                })
                .map(drop)
            }
            Self::Store => cx
                .open_window(options, |window, cx| {
                    cx.new(|cx| Store::new(path, window, cx))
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
