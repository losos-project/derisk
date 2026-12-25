//! Opening the login screen's window.

use std::os::unix::net::UnixStream;

use derisk_login::{
    greetd::Login,
    session::{Options, session_env},
    users::{LoginUser, regular_users},
    worker::spawn_worker,
};
use gpui::{
    App, AppContext as _, Bounds, WindowBounds, WindowDecorations, WindowOptions, px, size,
};
use mcsapi_theme::Theme;

use super::Greeter;

/// The person to fill in: whoever `--user` named, else the only regular
/// user, unless they are signed in already: then the list offers to go
/// back to their session.
fn preset(options: &Options, users: &[LoginUser]) -> Option<String> {
    options.user.clone().or_else(|| match users {
        [only] if only.session.is_none() => Some(only.name.clone()),
        _ => None,
    })
}

/// Runs the login screen until greetd has a session to start, or is gone.
///
/// # Errors
///
/// Returns an error when there is no command to start or greetd cannot be
/// reached.
pub fn run(options: Options) -> Result<(), String> {
    if options.command.is_empty() {
        return Err("derisk greeter needs the session's command after `--`".into());
    }
    let socket = std::env::var_os("GREETD_SOCK")
        .ok_or("GREETD_SOCK is not set; derisk greeter runs under greetd")?;
    let stream = UnixStream::connect(&socket)
        .map_err(|e| format!("cannot reach greetd on {}: {e}", socket.to_string_lossy()))?;
    let channels = spawn_worker(stream);
    let users = regular_users();
    let preset = preset(&options, &users);
    let auto_submit = preset.is_some();
    let login = Login::new(
        preset.unwrap_or_default(),
        options.command,
        session_env(options.env),
    );
    let mut parts = Some((login, users, auto_submit, channels));
    gpui_platform::application()
        .with_assets(mcsapi_components_gpui::Assets::new())
        .run(move |cx: &mut App| {
            mcsapi_components_gpui::bind_text_input_keys(cx);
            // Nobody has logged in, so there are no settings to follow.
            derisk_gpui_kit::theme::install(Theme::default(), cx);
            let Some((login, users, auto_submit, channels)) = parts.take() else {
                return;
            };
            let bounds = Bounds::centered(None, size(px(1280.0), px(800.0)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: None,
                window_decorations: Some(WindowDecorations::Client),
                app_id: Some("org.derisk.greeter".to_owned()),
                ..Default::default()
            };
            let opened = cx.open_window(options, |window, cx| {
                cx.new(|cx| Greeter::new((login, users, auto_submit), channels, window, cx))
            });
            if let Err(error) = opened {
                tracing::error!("opening the login screen: {error}");
                cx.quit();
                return;
            }
            cx.on_window_closed(|cx, _| cx.quit()).detach();
            cx.activate(true);
        });
    Ok(())
}
