//! The Store's state and what it does, without a window: the page and the
//! way back, the catalogue and what is installed, what the threads are
//! doing, and the orders it gives them. A window draws it and calls its
//! methods; it never waits, since the threads answer between frames.

mod orders;
mod page;
mod receive;
mod search;

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

pub use page::{Page, Said};

use crate::{catalog::Catalog, category::Category, flatpak::Installed, worker::Worker};

/// The store's state.
pub struct StoreModel {
    pub(crate) worker: Worker,
    /// Flathub's catalogue, once read.
    pub catalog: Option<Arc<Catalog>>,
    /// Why the catalogue could not be read.
    pub catalog_error: Option<String>,
    /// App IDs with release notes, newest release first.
    pub feed: Vec<String>,
    /// The installed apps, by ID.
    pub installed: HashMap<String, Installed>,
    /// Why the installed apps could not be listed, the last time: what is
    /// in `installed` is then from before.
    pub installed_error: Option<String>,
    /// IDs of the apps with an update waiting, as far as is known.
    pub updates: Vec<String>,
    /// Why Flathub could not be asked for updates, the last time.
    pub updates_error: Option<String>,
    /// Which check for updates answered last.
    pub(crate) updates_asked: u64,
    /// What the thread is doing, while it is.
    pub doing: Option<String>,
    /// Whether that can be cancelled: an install, an update or a fetch.
    pub stoppable: bool,
    /// How far along it says it is, from 0 to 1.
    pub progress: Option<f32>,
    /// The last line flatpak printed.
    pub line: String,
    /// What the last order did, or why it failed.
    pub status: Option<Result<String, String>>,
    /// The page shown.
    pub page: Page,
    /// The pages Back goes through, the latest last.
    pub history: Vec<Page>,
    /// What the search field holds.
    pub query: String,
    /// The last search and its results, by ID.
    pub results: Option<(String, Vec<String>)>,
    /// Ratings and reviews, by app ID, for the pages opened so far.
    pub said: HashMap<String, Said>,
    /// An app waiting for the person to confirm its removal.
    pub confirm: Option<String>,
    pub(crate) icons_asked: HashSet<String>,
}

impl std::fmt::Debug for StoreModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StoreModel")
            .field("page", &self.page)
            .field("installed", &self.installed.len())
            .field("doing", &self.doing)
            .finish_non_exhaustive()
    }
}

impl Default for StoreModel {
    fn default() -> Self {
        Self::new()
    }
}

impl StoreModel {
    /// Starts reading Flathub's catalogue from flatpak wherever it runs.
    #[must_use]
    pub fn new() -> Self {
        let mut model = Self::with_worker(Worker::start());
        if cfg!(target_arch = "wasm32") {
            model.doing = None;
            model.catalog_error = Some(
                "The Store installs apps with flatpak on the computer itself, which this demo \
                 in a browser does not have."
                    .into(),
            );
        }
        model
    }

    /// The store on `flatpak`, with reviews from `fetch`: for tests and
    /// previews, which ask nothing of the network.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub fn on(flatpak: Arc<dyn crate::flatpak::Flatpak>, fetch: crate::reviews::Fetch) -> Self {
        Self::with_worker(Worker::start_with(flatpak, fetch))
    }

    fn with_worker(worker: Worker) -> Self {
        Self {
            worker,
            catalog: None,
            catalog_error: None,
            feed: Vec::new(),
            installed: HashMap::new(),
            installed_error: None,
            updates: Vec::new(),
            updates_error: None,
            updates_asked: 0,
            doing: Some("Reading Flathub's catalogue".into()),
            stoppable: false,
            progress: None,
            line: String::new(),
            status: None,
            page: Page::Explore,
            history: Vec::new(),
            query: String::new(),
            results: None,
            said: HashMap::new(),
            confirm: None,
            icons_asked: HashSet::new(),
        }
    }

    /// Whether the thread is idle, which is when a button that gives it an
    /// order is enabled. A browser's build has no thread.
    #[must_use]
    pub fn idle(&self) -> bool {
        self.doing.is_none() && !cfg!(target_arch = "wasm32")
    }

    /// The name of app `id`, or its ID when the catalogue lacks it.
    #[must_use]
    pub fn name(&self, id: &str) -> String {
        self.catalog
            .as_ref()
            .and_then(|catalog| catalog.get(id))
            .map_or_else(|| id.to_owned(), |app| app.component.name.clone())
    }

    /// Opens `page`, with Back to return to the one left.
    pub fn go(&mut self, page: Page) {
        if self.page != page {
            let previous = std::mem::replace(&mut self.page, page);
            self.history.push(previous);
        }
        self.forget_failed();
        self.query.clear();
        self.confirm = None;
    }

    /// Goes back to the page before, if there is one.
    pub fn back(&mut self) {
        if let Some(page) = self.history.pop() {
            self.page = page;
            self.forget_failed();
            self.query.clear();
            self.confirm = None;
        }
    }

    /// Switches among a category's sections, which replace each other
    /// rather than stacking up Back.
    pub fn section(&mut self, category: Category, section: Option<String>) {
        self.page = Page::Category(category, section);
    }

    /// Whether the search field holds something, which then replaces the
    /// page.
    #[must_use]
    pub fn searching(&self) -> bool {
        !self.query.trim().is_empty()
    }
}
