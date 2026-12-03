//! The store as a service: one model behind a lock, the worker's events
//! folded into it on a thread of its own, and a [`Notify`] for what changed.

use std::{
    path::PathBuf,
    process::{Command, Stdio},
    sync::{Arc, Mutex, MutexGuard},
    time::{SystemTime, UNIX_EPOCH},
};

use derisk_store::{Order, Worker};

use super::{
    model::{Change, Model},
    view::{Action, Find, Page, Snapshot},
};

/// What the store tells its host when something changed.
pub trait Notify: Send + Sync + 'static {
    /// The view changed; ask for a new snapshot.
    fn snapshot(&self);

    /// An icon arrived, or was found missing: its file key and data URL.
    fn icon(&self, file: &str, url: Option<&str>);
}

/// The running store: its model and the worker behind it.
pub struct Store {
    model: Arc<Mutex<Model>>,
    worker: Arc<Worker>,
}

impl Store {
    /// Starts the worker on flatpak where it runs, and a thread folding its
    /// events into the model.
    pub fn start(notify: impl Notify) -> Self {
        Self::on(Worker::start(), notify)
    }

    /// The store on `worker`, for tests and hosts that make their own.
    pub fn on(worker: Worker, notify: impl Notify) -> Self {
        let model = Arc::new(Mutex::new(Model::new()));
        let worker = Arc::new(worker);
        let folded = Arc::clone(&model);
        let events = Arc::clone(&worker);
        let spawned = std::thread::Builder::new()
            .name("derisk-tauri-store".into())
            .spawn(move || {
                while let Some(event) = events.next() {
                    let change = {
                        let mut model = lock(&folded);
                        model.apply(event)
                    };
                    match change {
                        Change::Snapshot => notify.snapshot(),
                        Change::Icon { file, url } => notify.icon(&file, url.as_deref()),
                        Change::Nothing => {}
                    }
                }
            });
        if let Err(error) = spawned {
            tracing::error!(%error, "cannot start the store's thread");
        }
        Self { model, worker }
    }

    /// The current view, asking the worker for the page's reviews the first
    /// time it is drawn.
    pub fn snapshot(&self) -> Snapshot {
        let (snapshot, wanted) = {
            let mut model = lock(&self.model);
            let wanted = model.wants_reviews();
            let snapshot = model.snapshot(now());
            (snapshot, wanted)
        };
        if let Some(id) = wanted
            && !self.worker.reviews(&id)
        {
            tracing::warn!(%id, "the store's review thread is not answering");
        }
        snapshot
    }

    /// Opens a page.
    pub fn go(&self, page: Page) -> Snapshot {
        lock(&self.model).go(page);
        self.snapshot()
    }

    /// Goes back one page.
    pub fn back(&self) -> Snapshot {
        lock(&self.model).back();
        self.snapshot()
    }

    /// Searches, as typing in the search field does.
    pub fn search(&self, query: &str) -> Snapshot {
        lock(&self.model).search(query);
        self.snapshot()
    }

    /// The unified search's rows for `query`.
    pub fn find(&self, query: &str) -> Find {
        lock(&self.model).find(query)
    }

    /// Clears the status bar's last result.
    pub fn dismiss(&self) -> Snapshot {
        lock(&self.model).dismiss_status();
        self.snapshot()
    }

    /// Carries out an action on app `id`.
    pub fn act(&self, action: Action, id: Option<String>) -> Result<(), String> {
        match action {
            Action::ConfirmRemove => {
                if let Some(id) = id.as_deref() {
                    lock(&self.model).confirm_remove(id);
                }
                return Ok(());
            }
            Action::CancelRemove => {
                lock(&self.model).cancel_remove();
                return Ok(());
            }
            _ => {}
        }
        let removing = action == Action::Remove;
        if removing {
            let confirmed = id
                .as_deref()
                .is_some_and(|id| lock(&self.model).confirming(id));
            if !confirmed {
                return Err("Confirm the removal first".into());
            }
        }
        let order = {
            let model = lock(&self.model);
            model.order_for(action, id.as_deref())
        }
        .ok_or_else(|| "That action is not available".to_owned())?;
        if self.worker.send(order) {
            if removing {
                lock(&self.model).cancel_remove();
            }
            lock(&self.model).working();
            Ok(())
        } else {
            lock(&self.model).order_failed();
            Err("The store's thread is not answering".into())
        }
    }

    /// Installs the app a `.flatpakref` names, or adds the remote a
    /// `.flatpakrepo` describes.
    pub fn install_file(&self, path: PathBuf) -> Result<(), String> {
        if self.worker.send(Order::File(path)) {
            lock(&self.model).working();
            Ok(())
        } else {
            lock(&self.model).order_failed();
            Err("The store's thread is not answering".into())
        }
    }

    /// An icon's data URL, asking the worker for it the first time.
    pub fn icon(&self, file: &str) -> Option<String> {
        let cached = lock(&self.model).icon(file);
        if cached.is_some() {
            return cached;
        }
        let wanted = lock(&self.model).wants_icon(file);
        if let Some((file, size)) = wanted
            && !self.worker.icon(&file, size)
        {
            tracing::warn!(%file, "the store's icon thread is not answering");
        }
        cached
    }

    /// Opens a web link in the person's browser.
    pub fn open_link(&self, url: &str) -> Result<(), String> {
        let lower = url.to_ascii_lowercase();
        if !(lower.starts_with("http://") || lower.starts_with("https://")) {
            return Err("Only web links can be opened".into());
        }
        spawn("xdg-open", url)
    }
}

fn lock(model: &Mutex<Model>) -> MutexGuard<'_, Model> {
    match model.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

fn spawn(program: &str, arg: &str) -> Result<(), String> {
    Command::new(program)
        .arg(arg)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(drop)
        .map_err(|error| {
            tracing::warn!(%error, program, arg, "cannot open it");
            format!("Could not run {program}: {error}")
        })
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs() as i64)
}
