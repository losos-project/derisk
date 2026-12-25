//! Opening the installer's window.

use derisk_installer::Backend;
use gpui::{
    App, AppContext as _, Bounds, WindowBounds, WindowDecorations, WindowOptions, px, size,
};
use mcsapi_theme::Theme;

use super::InstallerView;

/// Runs the installer with the backend command `backend` until the window
/// closes or the compositor under it goes.
///
/// # Errors
///
/// Returns an error when there is no backend command or it cannot start.
pub fn run(backend: &[String]) -> Result<(), String> {
    if backend.is_empty() {
        return Err("derisk installer needs the backend's command after `--`".into());
    }
    let backend = Backend::start(backend)?;
    let mut parts = Some(backend);
    gpui_platform::application()
        .with_assets(mcsapi_components_gpui::Assets::new())
        .run(move |cx: &mut App| {
            mcsapi_components_gpui::bind_text_input_keys(cx);
            // No session yet, so no settings to follow: the default theme,
            // as the desktop it sets up.
            derisk_gpui_kit::theme::install(Theme::default(), cx);
            let Some(backend) = parts.take() else {
                return;
            };
            let bounds = Bounds::centered(None, size(px(1280.0), px(800.0)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: None,
                window_decorations: Some(WindowDecorations::Client),
                app_id: Some("org.derisk.installer".to_owned()),
                ..Default::default()
            };
            let opened = cx.open_window(options, |window, cx| {
                cx.new(|cx| InstallerView::new(backend, window, cx))
            });
            if let Err(error) = opened {
                tracing::error!("opening the installer: {error}");
                cx.quit();
                return;
            }
            cx.on_window_closed(|cx, _| cx.quit()).detach();
            cx.activate(true);
        });
    Ok(())
}
