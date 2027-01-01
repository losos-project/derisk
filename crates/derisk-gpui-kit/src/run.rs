//! Opening an app's window and keeping it on the desktop theme.

use std::time::Duration;

use crate::{ThemeWatch, theme::install};
use gpui::{
    App, Bounds, Render, Task, TitlebarOptions, WindowBounds, WindowHandle, WindowOptions, px, size,
};

/// Runs `view`, built by `build`, as the app `id` in a window of `title`
/// and `size` until it closes. This is how an app that lives in another
/// crate (the Agent) gets the same theme, fonts and window handling as the
/// core apps.
pub fn run_view<V: Render + 'static>(
    id: &str,
    title: &str,
    size: (f32, f32),
    build: impl FnOnce(&mut gpui::Window, &mut gpui::Context<V>) -> V + 'static,
) {
    launch(id, title, size, move |options, cx| {
        use gpui::AppContext as _;
        cx.open_window(options, |window, cx| cx.new(|cx| build(window, cx)))
    });
}

/// Opens the app `id` with `open`, given a window of `title` and `size`, and
/// runs it on the desktop theme until its window closes.
pub fn launch<V: Render + 'static>(
    id: &str,
    title: &str,
    (width, height): (f32, f32),
    open: impl FnOnce(WindowOptions, &mut App) -> Task<gpui::Result<WindowHandle<V>>> + 'static,
) {
    let (id, title) = (id.to_owned(), title.to_owned());
    gpui_platform::application()
        .with_assets(mcsapi_components_gpui::Assets::new())
        .run(move |cx: &mut App| {
            mcsapi_components_gpui::bind_text_input_keys(cx);
            mcsapi_components_gpui::bind_menu_keys(cx);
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
            open(options, cx).needed(title, cx);
            cx.on_window_closed(|cx, _| cx.quit()).detach();
            cx.activate(true);
        });
}

/// A window that an app is for.
pub trait Needed {
    /// Ends the app, and says why, when this window, named `name`, cannot
    /// open.
    fn needed(self, name: impl std::fmt::Display + 'static, cx: &App);
}

impl<V: Render + 'static> Needed for Task<gpui::Result<WindowHandle<V>>> {
    fn needed(self, name: impl std::fmt::Display + 'static, cx: &App) {
        cx.spawn(async move |cx| {
            if let Err(error) = self.await {
                tracing::error!("opening the {name} window: {error}");
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
    }
}
