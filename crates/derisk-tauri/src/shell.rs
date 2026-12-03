//! The window: the Tauri builder, its commands and its state. This is the
//! only module that knows about Tauri's windowing, so a compositor host can
//! call [`builder`] and make its own surface instead of using [`run`].

use std::{path::PathBuf, sync::Mutex};

use tauri::{
    Emitter as TauriEmitter, Manager, Runtime, WebviewUrl, WebviewWindowBuilder,
};

use crate::{
    commands::{self, Emitter},
    menu::{self, Menu, MenuEntry, MenuItem},
    store::{Action, Notify, Page, Snapshot, Store},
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
            commands::store_find,
            commands::store_act,
            commands::store_icon,
            commands::store_open_link,
            commands::store_dismiss,
            commands::store_theme,
        ])
        .setup(move |app| {
            let handle = app.handle().clone();
            let menu_handle = menu::start({
                let app = handle.clone();
                move |item| apply_menu(&app, item)
            });
            let notify = MenuNotify {
                app: handle.clone(),
                emitter: Emitter::new(handle.clone()),
                menu: menu_handle.clone(),
                categories: Mutex::new(None),
            };
            let store = Store::start(notify);
            if let Some(file) = launch.file {
                let name = file.display().to_string();
                if let Err(error) = store.install_file(file) {
                    return Err(format!("Cannot open {name}: {error}").into());
                }
            }
            store.go(launch.page);
            app.manage(store);
            if let Some(store) = app.try_state::<Store>() {
                let snapshot = store.snapshot();
                menu_handle.register(menu_specs(&snapshot));
            }
            Ok(())
        })
}

/// Emits the store's events, and keeps the global menu's categories current.
struct MenuNotify<R: Runtime> {
    app: tauri::AppHandle<R>,
    emitter: Emitter<R>,
    menu: menu::Handle,
    categories: Mutex<Option<Vec<String>>>,
}

impl<R: Runtime> MenuNotify<R> {
    /// Re-registers the menu when the catalogue's categories change.
    fn update_menu(&self) {
        let Some(store) = self.app.try_state::<Store>() else {
            return;
        };
        let snapshot = store.snapshot();
        let categories: Vec<String> = snapshot
            .nav
            .categories
            .iter()
            .map(|category| category.id.clone())
            .collect();
        let changed = match self.categories.lock() {
            Ok(mut last) => {
                if last.as_deref() == Some(categories.as_slice()) {
                    false
                } else {
                    *last = Some(categories);
                    true
                }
            }
            Err(error) => {
                tracing::warn!(%error, "the store's menu categories are poisoned");
                true
            }
        };
        if changed {
            self.menu.register(menu_specs(&snapshot));
        }
    }
}

impl<R: Runtime> Notify for MenuNotify<R> {
    fn snapshot(&self) {
        self.emitter.snapshot();
        self.update_menu();
    }

    fn icon(&self, file: &str, url: Option<&str>) {
        self.emitter.icon(file, url);
    }
}

/// The Store's menus, as the egui Store offers them.
fn menu_specs(snapshot: &Snapshot) -> Vec<Menu> {
    let mut go = vec![
        MenuEntry::item("go:explore", "Explore"),
        MenuEntry::item("go:installed", "Installed"),
    ];
    go.extend(snapshot.nav.categories.iter().map(|category| {
        MenuEntry::item(
            format!("go:category:{}", category.id),
            category.title.clone(),
        )
    }));
    go.push(MenuEntry::item("back", "Back"));
    go.push(MenuEntry::item("find", "Find…"));
    vec![
        Menu {
            title: "Go".to_owned(),
            entries: go,
        },
        Menu {
            title: "Store".to_owned(),
            entries: vec![
                MenuEntry::item("refresh", "Refresh"),
                MenuEntry::item("update-all", "Update all"),
            ],
        },
    ]
}

/// Carries out a global menu item against the running store.
fn apply_menu<R: Runtime>(app: &tauri::AppHandle<R>, item: MenuItem) {
    let Some(store) = app.try_state::<Store>() else {
        tracing::warn!(?item, "the store is not ready for a menu item");
        return;
    };
    match item {
        MenuItem::Explore => {
            store.go(Page::Explore);
        }
        MenuItem::Installed => {
            store.go(Page::Installed);
        }
        MenuItem::Category(category) => {
            store.go(Page::Category {
                category,
                section: None,
            });
        }
        MenuItem::Back => {
            store.back();
        }
        MenuItem::Find => {
            if let Err(error) = app.emit("store://find", ()) {
                tracing::warn!(%error, "cannot emit the store's find event");
            }
        }
        MenuItem::Refresh => {
            if let Err(error) = store.act(Action::Refresh, None) {
                tracing::warn!(%error, "cannot refresh the store's catalogue");
            }
        }
        MenuItem::UpdateAll => {
            if let Err(error) = store.act(Action::UpdateAll, None) {
                tracing::warn!(%error, "cannot update all of the store's apps");
            }
        }
    }
    if let Err(error) = app.emit("store://changed", ()) {
        tracing::warn!(%error, "cannot emit the store's change");
    }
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
