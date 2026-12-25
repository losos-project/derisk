//! Opening the setup's window.

use std::path::PathBuf;

use derisk_setup::Setup;
use gpui::{
    App, AppContext as _, Bounds, WindowBounds, WindowDecorations, WindowOptions, px, size,
};
use mcsapi_theme::Theme;

use super::{Keymap, SetupView};

/// Runs the first-boot setup until it finishes or the window closes. With
/// `dry_run` the pages are drawn but nothing is run or saved. `keymap` is
/// the socket the compositor listens on for the layout to type in.
pub fn run(dry_run: bool, keymap: Option<PathBuf>) {
    let mut parts = Some((Setup::new(dry_run), Keymap::connect(keymap.as_deref())));
    gpui_platform::application()
        .with_assets(mcsapi_components_gpui::Assets::new())
        .run(move |cx: &mut App| {
            mcsapi_components_gpui::bind_text_input_keys(cx);
            // No session yet, so no settings to follow: the default theme,
            // as the desktop it sets up.
            derisk_gpui_kit::theme::install(Theme::default(), cx);
            let Some((state, keymap)) = parts.take() else {
                return;
            };
            let bounds = Bounds::centered(None, size(px(1280.0), px(800.0)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: None,
                window_decorations: Some(WindowDecorations::Client),
                app_id: Some("org.derisk.setup".to_owned()),
                ..Default::default()
            };
            let opened = cx.open_window(options, |window, cx| {
                cx.new(|cx| SetupView::new(state, keymap, window, cx))
            });
            if let Err(error) = opened {
                tracing::error!("opening the setup: {error}");
                cx.quit();
                return;
            }
            cx.on_window_closed(|cx, _| cx.quit()).detach();
            cx.activate(true);
        });
}
