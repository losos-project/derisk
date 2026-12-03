//! The window: the Tauri builder, its commands and its state. This is the
//! only module that knows about Tauri's windowing, so a compositor host can
//! call [`builder`] and make its own surface instead of using [`run`].

use std::path::PathBuf;

use tauri::{Manager, Runtime, WebviewUrl, WebviewWindowBuilder};

use crate::{
    commands::{self, Emitter},
    store::{Page, Store},
};

/// What the store was asked to open.
pub struct Launch {
    /// The page to show.
    pub page: Page,
    /// A `.flatpakref` or `.flatpakrepo` to install, when one was opened.
    pub file: Option<PathBuf>,
}

/// The Tauri builder with every command the store's frontend calls, and the
/// setup that starts the store. It creates no window: a compositor host makes
/// its own surface.
pub fn builder<R: Runtime>(launch: Launch) -> tauri::Builder<R> {
    tauri::Builder::new()
        .invoke_handler(tauri::generate_handler![
            commands::store_snapshot,
            commands::store_go,
            commands::store_back,
            commands::store_search,
            commands::store_act,
            commands::store_icon,
            commands::store_open_link,
            commands::store_dismiss,
            commands::store_theme,
        ])
        .setup(move |app| {
            let handle = app.handle().clone();
            let store = Store::start(Emitter::new(handle.clone()));
            if let Some(file) = launch.file {
                let name = file.display().to_string();
                if let Err(error) = store.install_file(file) {
                    return Err(format!("Cannot open {name}: {error}").into());
                }
            }
            store.go(launch.page);
            app.manage(store);
            Ok(())
        })
}

/// Reads the command line the way the desktop file's Exec line gives it:
/// `derisk-tauri store [--action installed] [FILE.flatpakref]`.
pub fn parse_args(args: impl IntoIterator<Item = String>) -> Result<Launch, miette::Report> {
    let mut args = args.into_iter();
    let _program = args.next();
    let mut rest = args.peekable();
    let mut page = Page::Explore;
    let mut file = None;
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "store" => {}
            "--action" => {
                let Some(action) = rest.next() else {
                    return Err(miette::miette!("--action needs a value"));
                };
                page = match action.as_str() {
                    "installed" => Page::Installed,
                    other => return Err(miette::miette!("unknown store action: {other}")),
                };
            }
            other if other.starts_with('-') => {
                return Err(miette::miette!("unknown store option: {other}"));
            }
            other => {
                file = Some(PathBuf::from(other));
                page = Page::Installed;
            }
        }
    }
    Ok(Launch { page, file })
}

/// Opens the store's window and runs it.
pub fn run(launch: Launch) -> miette::Result<()> {
    let app = builder::<tauri::Wry>(launch)
        .build(tauri::generate_context!())
        .map_err(|error| miette::miette!("cannot build the store: {error}"))?;
    WebviewWindowBuilder::new(&app, "main", WebviewUrl::App("index.html".into()))
        .title("Store")
        .decorations(false)
        .inner_size(1100.0, 760.0)
        .build()
        .map_err(|error| miette::miette!("cannot create the store window: {error}"))?;
    app.run(|_, _| {});
    Ok(())
}
