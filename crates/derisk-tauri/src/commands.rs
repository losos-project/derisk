//! The commands the frontend calls, thin wrappers over the store.

use serde::Serialize;
use tauri::{Emitter as TauriEmitter, Runtime};

use crate::{
    store::{
        Notify, Store,
        view::{Action, Find, Page, Snapshot},
    },
    theme::ThemeTokens,
};

/// The store's current view.
#[tauri::command]
pub fn store_snapshot(store: tauri::State<'_, Store>) -> Snapshot {
    store.snapshot()
}

/// Opens a page.
#[tauri::command]
pub fn store_go(page: Page, store: tauri::State<'_, Store>) -> Snapshot {
    store.go(page)
}

/// Goes back one page.
#[tauri::command]
pub fn store_back(store: tauri::State<'_, Store>) -> Snapshot {
    store.back()
}

/// Searches, as typing in the search field does.
#[tauri::command]
pub fn store_search(query: String, store: tauri::State<'_, Store>) -> Snapshot {
    store.search(&query)
}

/// The unified search's rows for a query.
#[tauri::command]
pub fn store_find(query: String, store: tauri::State<'_, Store>) -> Find {
    store.find(&query)
}

/// The theme tokens the frontend draws with.
#[tauri::command]
pub fn store_theme() -> ThemeTokens {
    crate::theme::tokens()
}

/// Carries out an action on an app.
#[tauri::command]
pub fn store_act(
    action: Action,
    id: Option<String>,
    store: tauri::State<'_, Store>,
) -> Result<(), String> {
    store.act(action, id)
}

/// An icon's data URL, asking the worker for it the first time.
#[tauri::command]
pub fn store_icon(file: String, store: tauri::State<'_, Store>) -> Option<String> {
    store.icon(&file)
}

/// Opens a web link in the person's browser.
#[tauri::command]
pub fn store_open_link(url: String, store: tauri::State<'_, Store>) -> Result<(), String> {
    store.open_link(&url)
}

/// Clears the status bar's last result.
#[tauri::command]
pub fn store_dismiss(store: tauri::State<'_, Store>) -> Snapshot {
    store.dismiss()
}

/// Tells the frontend about changes by emitting events on the app handle.
pub struct Emitter<R: Runtime>(tauri::AppHandle<R>);

impl<R: Runtime> Emitter<R> {
    /// An emitter for `handle`'s window.
    pub fn new(handle: tauri::AppHandle<R>) -> Self {
        Self(handle)
    }
}

/// An icon's event payload.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct IconEvent<'a> {
    file: &'a str,
    url: Option<&'a str>,
}

impl<R: Runtime> Notify for Emitter<R> {
    fn snapshot(&self) {
        if let Err(error) = self.0.emit("store://changed", ()) {
            tracing::warn!(%error, "cannot emit the store's change");
        }
    }

    fn icon(&self, file: &str, url: Option<&str>) {
        if let Err(error) = self.0.emit("store://icon", IconEvent { file, url }) {
            tracing::warn!(%error, %file, "cannot emit the store's icon");
        }
    }
}
