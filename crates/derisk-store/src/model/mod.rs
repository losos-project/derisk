//! The Store's state and what it does, without a window: the page and the
//! way back, the catalogue and what is installed, what the threads are
//! doing, and the orders it gives them. A window draws it and calls its
//! methods; it never waits, since the threads answer between frames.

mod apps;
mod developers;
mod extras;
mod get;
mod orders;
mod packages;
mod page;
mod pictures;
mod receive;
mod search;
mod stores;

use derisk_words::t;
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

pub use apps::Apps;
pub use packages::{Handing, Opened};
pub use page::{Page, Said};
use pictures::Pictures;
pub use stores::{Answer, Next, Stores};

use crate::{App, Developer, Facts, catalog::Catalog, flatpak::Installed, worker::Worker};

/// The store's state.
pub struct StoreModel {
    pub(crate) worker: Worker,
    /// The remotes' catalogue, once read.
    pub catalog: Option<Arc<Catalog>>,
    /// Why the catalogue could not be read.
    pub catalog_error: Option<String>,
    /// App IDs with release notes, newest release first.
    pub feed: Vec<String>,
    /// The installed apps, by ID.
    pub installed: HashMap<String, Installed>,
    /// The same, as they describe themselves.
    pub(crate) own: Arc<HashMap<String, App>>,
    /// Why the installed apps could not be listed, the last time: what is
    /// in `installed` is then from before.
    pub installed_error: Option<String>,
    /// IDs of the apps with an update waiting, as far as is known.
    pub updates: Vec<String>,
    /// Why no remote could be asked for updates, the last time.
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
    /// The developers looked for so far, by the ID of the app.
    developers: HashMap<String, Developer>,
    /// What flatpak knows of the apps whose pages were opened, by whole ref:
    /// `None` until it answers, and when it could not.
    pub facts: HashMap<String, Option<Facts>>,
    /// An app waiting for the person to confirm its removal.
    pub confirm: Option<String>,
    /// What is known of other systems' apps.
    pub stores: Stores,
    /// What the person can do about the last order, when it failed.
    pub next: Option<Next>,
    /// The package file it was opened on.
    pub(crate) package: Option<Opened>,
    pub(crate) pictures: Pictures,
    pub(crate) icons_asked: HashSet<String>,
    /// The facts and screenshots that were asked for and are not here.
    pub(crate) wanted: HashSet<String>,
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
    /// Starts reading the remotes' catalogues from flatpak wherever it runs.
    #[must_use]
    pub fn new() -> Self {
        let mut model = Self::with_worker(Worker::start());
        if cfg!(target_arch = "wasm32") {
            model.doing = None;
            model.catalog_error = Some(
                t!(
                    "The Store installs apps on the computer itself, which this demo in a browser \
                 cannot do."
                )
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
        Self::with(flatpak, fetch, Arc::new(crate::stores::Without))
    }

    /// The same, with other systems' apps from `programs`.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub fn with(
        flatpak: Arc<dyn crate::flatpak::Flatpak>,
        fetch: crate::reviews::Fetch,
        programs: Arc<dyn crate::stores::Programs>,
    ) -> Self {
        Self::with_worker(Worker::start_with(flatpak, fetch, programs))
    }

    fn with_worker(worker: Worker) -> Self {
        Self {
            worker,
            catalog: None,
            catalog_error: None,
            feed: Vec::new(),
            installed: HashMap::new(),
            own: Arc::default(),
            installed_error: None,
            updates: Vec::new(),
            updates_error: None,
            updates_asked: 0,
            doing: Some(t!("Reading the catalogue").into()),
            stoppable: false,
            progress: None,
            line: String::new(),
            status: None,
            page: Page::Explore,
            history: Vec::new(),
            query: String::new(),
            results: None,
            said: HashMap::new(),
            developers: HashMap::new(),
            facts: HashMap::new(),
            wanted: HashSet::new(),
            confirm: None,
            stores: Stores::default(),
            next: None,
            package: None,
            pictures: Pictures::default(),
            icons_asked: HashSet::new(),
        }
    }

    /// Whether the thread is idle, which is when a button that gives it an
    /// order is enabled. A browser's build has no thread.
    #[must_use]
    pub fn idle(&self) -> bool {
        self.doing.is_none() && !cfg!(target_arch = "wasm32")
    }

    /// The name of app `id`, or its ID when nothing tells it.
    #[must_use]
    pub fn name(&self, id: &str) -> String {
        let apps = self.apps();
        let app = apps.get(id);
        app.map_or_else(|| id.to_owned(), |app| app.component.name.clone())
    }
}
