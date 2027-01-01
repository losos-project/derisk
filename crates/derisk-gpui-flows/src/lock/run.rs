//! Opening the lock screen's window.

use std::path::PathBuf;

use gpui::{
    App, AppContext as _, Bounds, WindowBounds, WindowDecorations, WindowOptions, px, size,
};

use super::LockView;
use derisk_gpui_kit::ThemeWatch;

/// What `derisk-gpui lock` was asked.
#[derive(Clone, Debug)]
pub struct Options {
    /// Whose screen it is.
    pub user: String,
    /// Whether "Switch user" shows.
    pub switch: bool,
    /// The `derisk` executable, for PAM.
    pub program: PathBuf,
}

impl Options {
    /// Reads `--user NAME`, `--switch` and `--derisk PATH`; `derisk` is
    /// found beside this executable otherwise.
    ///
    /// # Errors
    ///
    /// Returns what is wrong with the arguments.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let mut user = None;
        let mut switch = false;
        let mut program = std::env::current_exe()
            .map_err(|e| e.to_string())?
            .with_file_name("derisk");
        let mut args = args.iter();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--switch" => switch = true,
                "--user" => user = args.next().cloned(),
                "--derisk" => {
                    program = args
                        .next()
                        .map(PathBuf::from)
                        .ok_or("--derisk needs a path")?;
                }
                other => return Err(format!("unknown option {other}")),
            }
        }
        let user = user
            .filter(|u| !u.is_empty())
            .ok_or("--user needs a name")?;
        Ok(Self {
            user,
            switch,
            program,
        })
    }

    /// The arguments [`Options::parse`] reads back into these options.
    #[must_use]
    pub fn to_args(&self) -> Vec<String> {
        let mut args = vec!["--user".to_owned(), self.user.clone()];
        if self.switch {
            args.push("--switch".to_owned());
        }
        args
    }
}

/// Runs the lock screen until PAM accepted a password or a finger, which
/// exits with status 0.
pub fn run(options: Options) {
    let mut options = Some(options);
    gpui_platform::application()
        .with_assets(mcsapi_components_gpui::Assets::new())
        .run(move |cx: &mut App| {
            mcsapi_components_gpui::bind_text_input_keys(cx);
            // The person's own theme: this runs as them.
            derisk_gpui_kit::theme::install(ThemeWatch::default().poll().unwrap_or_default(), cx);
            let Some(options) = options.take() else {
                return;
            };
            let bounds = Bounds::centered(None, size(px(1280.0), px(800.0)), cx);
            let window = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: None,
                window_decorations: Some(WindowDecorations::Client),
                app_id: Some("org.derisk.lock".to_owned()),
                ..Default::default()
            };
            let opened = cx.open_window(window, move |window, cx| {
                cx.new(|cx| LockView::new(&options, window, cx))
            });
            cx.spawn(async move |_| {
                if let Err(error) = opened.await {
                    tracing::error!("opening the lock screen: {error}");
                    std::process::exit(1);
                }
            })
            .detach();
            cx.on_window_closed(|_, _| std::process::exit(1)).detach();
            cx.activate(true);
        });
}
