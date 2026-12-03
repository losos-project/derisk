//! The store's state: the same fields the egui app keeps, with icons as
//! data URLs instead of textures, folded from the worker's events.

use std::{
    collections::HashMap,
    io::Cursor,
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use derisk_store::{
    App, Catalog, Category, Order,
    appstream::{Block, Release},
    flatpak::Installed,
    reviews::{Ratings, Review, Reviews, stars},
    worker::Event,
};
use mcsapi_ui::egui::ColorImage;

use super::view::{
    Action, ActionView, AppPage, BlockView, Card, CategoryLink, DetailRow, Empty, Find, FindKind,
    FindRow, Header, InstalledRow, LinkView, Message, Nav, NavCategory, NewsItem, Page,
    RatingsView, ReleaseView, ReviewView, Section, Snapshot, Status, View, category_from_id,
    category_id,
};

/// How many releases the front page's feed shows.
const FEED: usize = 40;
/// How many of your apps' releases the front page shows above the rest.
const YOURS: usize = 6;

/// An icon, once asked for.
enum IconState {
    Asked,
    Ready(String),
    Missing,
}

/// An app's ratings and reviews, once asked for.
enum Said {
    Asked,
    Ready(Reviews),
    Failed(String),
}

/// What an event changed, and what the service should tell the frontend.
pub enum Change {
    /// The view changed: send a snapshot.
    Snapshot,
    /// An icon arrived, or was found missing.
    Icon {
        /// Its file key.
        file: String,
        /// Its data URL, or `None` when it could not be decoded.
        url: Option<String>,
    },
    /// Nothing the frontend needs to hear about.
    Nothing,
}

/// The store's whole state.
pub struct Model {
    /// Where flatpak runs, once the thread knows.
    place: Option<Option<String>>,
    catalog: Option<Arc<Catalog>>,
    catalog_error: Option<String>,
    /// The release feed, app IDs newest first.
    feed: Vec<String>,
    installed: HashMap<String, Installed>,
    updates: Vec<String>,
    doing: Option<String>,
    progress: Option<f32>,
    line: String,
    status: Option<Result<String, String>>,
    page: Page,
    back: Vec<Page>,
    query: String,
    /// The last search and its results, by ID.
    results: Option<(String, Vec<String>)>,
    icons: HashMap<String, IconState>,
    said: HashMap<String, Said>,
    /// An app waiting for the person to confirm its removal.
    confirm: Option<String>,
}

impl Default for Model {
    fn default() -> Self {
        Self::new()
    }
}

impl Model {
    /// A store that has just started reading Flathub's catalogue.
    pub fn new() -> Self {
        Self {
            place: None,
            catalog: None,
            catalog_error: None,
            feed: Vec::new(),
            installed: HashMap::new(),
            updates: Vec::new(),
            doing: Some("Reading Flathub's catalogue".into()),
            progress: None,
            line: String::new(),
            status: None,
            page: Page::Explore,
            back: Vec::new(),
            query: String::new(),
            results: None,
            icons: HashMap::new(),
            said: HashMap::new(),
            confirm: None,
        }
    }

    /// Folds one worker event into the state.
    pub fn apply(&mut self, event: Event) -> Change {
        match event {
            Event::Place(place) => self.place = Some(place),
            Event::Doing(doing) => {
                self.doing = Some(doing);
                self.progress = None;
                self.line.clear();
            }
            Event::Catalog(Ok(catalog)) => {
                self.catalog_error = None;
                self.results = None;
                let now = now();
                self.feed = catalog
                    .news(now, |_| true)
                    .into_iter()
                    .map(|news| news.app.id().to_owned())
                    .collect();
                self.catalog = Some(catalog);
            }
            Event::Catalog(Err(error)) => self.catalog_error = Some(error),
            Event::Installed(installed) => {
                self.installed = installed
                    .into_iter()
                    .map(|installed| (installed.id.clone(), installed))
                    .collect();
            }
            Event::Updates(updates) => self.updates = updates.unwrap_or_default(),
            Event::Idle => {
                self.doing = None;
                self.progress = None;
            }
            Event::Line { line, progress } => {
                self.line = line;
                if progress.is_some() {
                    self.progress = progress;
                }
            }
            Event::Done(done) => {
                self.doing = None;
                self.progress = None;
                self.status = match done {
                    Ok(message) if message.is_empty() => None,
                    done => Some(done),
                };
            }
            Event::Icon { file, image } => {
                let url = image.as_ref().and_then(encode_icon);
                let state = match &url {
                    Some(url) => IconState::Ready(url.clone()),
                    None => IconState::Missing,
                };
                self.icons.insert(file.clone(), state);
                return Change::Icon { file, url };
            }
            Event::Reviews { id, reviews } => {
                let said = match reviews {
                    Ok(reviews) => Said::Ready(reviews),
                    Err(error) => Said::Failed(error),
                };
                self.said.insert(id, said);
            }
        }
        Change::Snapshot
    }

    /// Opens a page, remembering the one left behind for Back.
    pub fn go(&mut self, page: Page) {
        if let Page::Search { query } = &page {
            self.query = query.clone();
        } else {
            self.query.clear();
        }
        if self.page != page {
            // Sections replace each other rather than stacking up Back.
            let replaces = matches!(
                (&self.page, &page),
                (
                    Page::Category { category: before, .. },
                    Page::Category { category: after, .. }
                ) if before == after
            );
            if replaces {
                self.page = page;
            } else {
                let previous = std::mem::replace(&mut self.page, page);
                self.back.push(previous);
            }
        }
        self.confirm = None;
    }

    /// Goes back one page, if there is one.
    pub fn back(&mut self) {
        if let Some(page) = self.back.pop() {
            self.page = page;
            self.query.clear();
            self.confirm = None;
        }
    }

    /// Searches, as typing in the search field does.
    pub fn search(&mut self, query: &str) {
        self.query = query.to_owned();
        self.confirm = None;
        let page = Page::Search {
            query: query.to_owned(),
        };
        if query.trim().is_empty() {
            if matches!(self.page, Page::Search { .. })
                && let Some(previous) = self.back.pop()
            {
                self.page = previous;
            }
            return;
        }
        if matches!(self.page, Page::Search { .. }) {
            self.page = page;
        } else {
            let previous = std::mem::replace(&mut self.page, page);
            self.back.push(previous);
        }
    }

    /// The unified search's rows for `query`, ranked here in Rust.
    pub fn find(&self, query: &str) -> Find {
        let trimmed = query.trim();
        if let Some(command) = trimmed.strip_prefix('>') {
            let needle = command.trim().to_lowercase();
            let rows = self
                .commands()
                .into_iter()
                .filter(|row| row.title.to_lowercase().contains(&needle))
                .collect();
            return Find {
                query: query.to_owned(),
                rows,
            };
        }
        let needle = trimmed.to_lowercase();
        if needle.is_empty() {
            let mut rows = self.page_rows();
            rows.extend(
                self.categories()
                    .into_iter()
                    .filter(|category| category.count > 0)
                    .map(category_row),
            );
            rows.extend(self.commands());
            return Find {
                query: query.to_owned(),
                rows,
            };
        }
        let mut rows: Vec<FindRow> = self
            .page_rows()
            .into_iter()
            .chain(
                self.categories()
                    .into_iter()
                    .filter(|category| category.count > 0)
                    .map(category_row),
            )
            .filter(|row| row.title.to_lowercase().contains(&needle))
            .collect();
        rows.sort_by_key(|row| !row.title.to_lowercase().starts_with(&needle));
        if let Some(catalog) = &self.catalog {
            let left = 50usize.saturating_sub(rows.len());
            rows.extend(
                catalog
                    .search(&needle)
                    .into_iter()
                    .take(left)
                    .map(|app| FindRow {
                        kind: FindKind::App,
                        title: app.component.name.clone(),
                        detail: app.component.summary.clone(),
                        page: Some(Page::App {
                            id: app.id().to_owned(),
                        }),
                        action: None,
                        id: Some(app.id().to_owned()),
                    }),
            );
        }
        rows.truncate(50);
        Find {
            query: query.to_owned(),
            rows,
        }
    }

    /// The pages the sidebar lists, in its order.
    fn page_rows(&self) -> Vec<FindRow> {
        vec![
            FindRow {
                kind: FindKind::Page,
                title: "Explore".to_owned(),
                detail: String::new(),
                page: Some(Page::Explore),
                action: None,
                id: None,
            },
            FindRow {
                kind: FindKind::Page,
                title: self.installed_label(),
                detail: String::new(),
                page: Some(Page::Installed),
                action: None,
                id: None,
            },
        ]
    }

    /// The commands the unified search offers.
    fn commands(&self) -> Vec<FindRow> {
        let mut rows = vec![FindRow {
            kind: FindKind::Command,
            title: "Refresh".to_owned(),
            detail: String::new(),
            page: None,
            action: Some(Action::Refresh),
            id: None,
        }];
        if !self.updates.is_empty() {
            rows.push(FindRow {
                kind: FindKind::Command,
                title: "Update all".to_owned(),
                detail: String::new(),
                page: None,
                action: Some(Action::UpdateAll),
                id: None,
            });
        }
        rows
    }

    /// The installed page's label, with how many apps have updates waiting.
    fn installed_label(&self) -> String {
        match self.updates.len() {
            0 => "Installed".to_owned(),
            count => format!("Installed ({count} to update)"),
        }
    }

    /// Asks the person to confirm removing app `id`.
    pub fn confirm_remove(&mut self, id: &str) {
        self.confirm = Some(id.to_owned());
    }

    /// Forgets a removal the person did not confirm.
    pub fn cancel_remove(&mut self) {
        self.confirm = None;
    }

    /// Clears the last result from the status bar.
    pub fn dismiss_status(&mut self) {
        self.status = None;
    }

    /// Whether app `id` is waiting for its removal to be confirmed.
    pub fn confirming(&self, id: &str) -> bool {
        self.confirm.as_deref() == Some(id)
    }

    /// Notes that an order went to the worker, so clicks are ignored until
    /// it finishes.
    pub fn working(&mut self) {
        self.status = None;
        self.doing = Some("Working…".into());
    }

    /// Notes that the worker did not take an order.
    pub fn order_failed(&mut self) {
        self.status = Some(Err("The store's thread is not answering".into()));
    }

    /// The worker order an action asks for, when it can be made.
    pub fn order_for(&self, action: Action, id: Option<&str>) -> Option<Order> {
        let named = |id: &str| {
            let name = self.name(id);
            (id.to_owned(), name)
        };
        match action {
            Action::Install => {
                let id = id?;
                let (id, name) = named(id);
                Some(Order::Install { id, name })
            }
            Action::Remove => {
                let id = id?;
                let installed = self.installed.get(id)?;
                Some(Order::Remove {
                    id: id.to_owned(),
                    name: self.name(id),
                    installation: installed.installation.clone(),
                })
            }
            Action::Update => Some(Order::Update(id.map(named))),
            Action::UpdateAll => Some(Order::Update(None)),
            Action::Refresh => Some(Order::Refresh),
            Action::Open => {
                let id = id?;
                let desktop = self
                    .catalog
                    .as_ref()
                    .and_then(|catalog| catalog.get(id))
                    .and_then(|app| app.component.launchable.as_deref())
                    .map_or(id, |launchable| launchable.trim_end_matches(".desktop"))
                    .to_owned();
                Some(Order::Open(desktop))
            }
            Action::ConfirmRemove | Action::CancelRemove => None,
        }
    }

    /// The app ID whose reviews the current page wants, marking them asked.
    pub fn wants_reviews(&mut self) -> Option<String> {
        let Page::App { id } = &self.page else {
            return None;
        };
        if self.said.contains_key(id) {
            return None;
        }
        let id = id.clone();
        self.said.insert(id.clone(), Said::Asked);
        Some(id)
    }

    /// The icon file and size to ask the worker for, marking it asked.
    pub fn wants_icon(&mut self, file: &str) -> Option<(String, u32)> {
        if self.icons.contains_key(file) {
            return None;
        }
        let size =
            self.catalog
                .as_ref()?
                .apps()
                .iter()
                .find_map(|app| match &app.component.icon {
                    Some((name, size)) if name == file => Some(*size),
                    _ => None,
                })?;
        self.icons.insert(file.to_owned(), IconState::Asked);
        Some((file.to_owned(), size))
    }

    /// An icon's data URL, when it has been decoded.
    pub fn icon(&self, file: &str) -> Option<String> {
        match self.icons.get(file) {
            Some(IconState::Ready(url)) => Some(url.clone()),
            Some(IconState::Asked | IconState::Missing) | None => None,
        }
    }

    /// The whole view of the current page, with `now` stamped into the
    /// relative times.
    pub fn snapshot(&self, now: i64) -> Snapshot {
        Snapshot {
            header: self.header(),
            nav: self.nav(),
            status: self.status(),
            view: self.view(now),
        }
    }

    fn header(&self) -> Header {
        let query = self.query.trim().to_lowercase();
        if !query.is_empty() {
            let count = match &self.catalog {
                Some(catalog) => self.search_ids(&query, catalog).len(),
                None => self.results.as_ref().map_or(0, |(_, ids)| ids.len()),
            };
            return Header {
                title: "Search".to_owned(),
                description: format!("{count} apps match “{}”", self.query.trim()),
            };
        }
        match &self.page {
            Page::Explore => {
                let description = match self.machine() {
                    Some(machine) => format!(
                        "Apps install into the {machine} machine and open on your desktop from there."
                    ),
                    None => "Apps from Flathub, and what is new in them.".to_owned(),
                };
                Header {
                    title: "Explore".to_owned(),
                    description,
                }
            }
            Page::Category { category, .. } => {
                let (title, description) = match category_from_id(category) {
                    Some(category) => (
                        category.name().to_owned(),
                        self.catalog
                            .as_ref()
                            .map(|catalog| format!("{} apps", catalog.count(category)))
                            .unwrap_or_default(),
                    ),
                    None => (category.clone(), String::new()),
                };
                Header { title, description }
            }
            Page::App { id } => {
                let (title, description) =
                    match self.catalog.as_ref().and_then(|catalog| catalog.get(id)) {
                        Some(app) => {
                            let mut by = app.component.developer.clone();
                            if app.component.verified {
                                by.push_str(if by.is_empty() {
                                    "✔ Verified"
                                } else {
                                    " · ✔ Verified"
                                });
                            }
                            (app.component.name.clone(), by)
                        }
                        None => (id.clone(), String::new()),
                    };
                Header { title, description }
            }
            Page::Installed => {
                let title = match self.machine() {
                    Some(machine) => format!("Installed in {machine}"),
                    None => "Installed".to_owned(),
                };
                let description = match self.installed.len() {
                    0 => String::new(),
                    1 => "1 app from Flathub".to_owned(),
                    n => format!("{n} apps from Flathub"),
                };
                Header { title, description }
            }
            Page::Search { .. } => Header {
                title: "Search".to_owned(),
                description: format!("0 apps match “{}”", self.query.trim()),
            },
        }
    }

    fn nav(&self) -> Nav {
        Nav {
            categories: self.categories(),
            page: self.page.clone(),
            can_go_back: !self.back.is_empty(),
            installed_label: self.installed_label(),
        }
    }

    fn categories(&self) -> Vec<NavCategory> {
        Category::ALL
            .into_iter()
            .filter(|&category| {
                self.catalog
                    .as_ref()
                    .is_none_or(|catalog| catalog.count(category) > 0)
            })
            .map(|category| {
                let count = self
                    .catalog
                    .as_ref()
                    .map_or(0, |catalog| catalog.count(category));
                NavCategory {
                    id: category_id(category).to_owned(),
                    title: category.name().to_owned(),
                    count,
                    count_text: format!("{count} apps"),
                }
            })
            .collect()
    }

    fn status(&self) -> Status {
        let machine = self.machine();
        Status {
            place: machine.map(str::to_owned),
            doing: self.doing.clone(),
            progress: self.progress,
            line: self.line.clone(),
            message: self.status.as_ref().map(|result| match result {
                Ok(text) => Message {
                    ok: true,
                    text: text.clone(),
                },
                Err(text) => Message {
                    ok: false,
                    text: text.clone(),
                },
            }),
            idle_text: match machine {
                Some(machine) => format!("Apps install into the {machine} machine"),
                None => "Apps from Flathub".to_owned(),
            },
            idle: self.doing.is_none() && self.place.is_some(),
            refresh: ActionView {
                action: Action::Refresh,
                label: "Refresh".to_owned(),
                enabled: self.doing.is_none(),
                destructive: false,
                outline: true,
                tooltip: Some(
                    "Fetch Flathub's catalogue again and look for updates".to_owned(),
                ),
            },
        }
    }

    fn view(&self, now: i64) -> View {
        let Some(catalog) = &self.catalog else {
            return View::Loading {
                doing: self.doing.clone(),
                error: self.catalog_error.clone(),
                reading: match self.machine() {
                    Some(machine) => format!("Reading Flathub's catalogue in {machine}"),
                    None => "Reading Flathub's catalogue".to_owned(),
                },
                retry: ActionView {
                    action: Action::Refresh,
                    label: "Try again".to_owned(),
                    enabled: self.doing.is_none(),
                    destructive: false,
                    outline: false,
                    tooltip: None,
                },
                empty: self.catalog_error.as_ref().map(|error| Empty {
                    title: "Flathub's catalogue could not be read".to_owned(),
                    text: error.clone(),
                }),
            };
        };
        let query = self.query.trim().to_lowercase();
        if !query.is_empty() {
            let ids = self.search_ids(&query, catalog);
            let apps: Vec<Card> = ids
                .iter()
                .filter_map(|id| catalog.get(id))
                .map(|app| self.card(app))
                .collect();
            let empty = apps.is_empty().then(|| Empty {
                title: "No apps found".to_owned(),
                text: format!("Nothing on Flathub matches “{}”.", self.query.trim()),
            });
            return View::Search {
                query: self.query.clone(),
                apps,
                empty,
            };
        }
        match &self.page {
            Page::Explore => self.explore(catalog, now),
            Page::Category { category, section } => {
                self.category(catalog, category, section.as_deref())
            }
            Page::App { id } => View::App(self.app_page(catalog, id, now)),
            Page::Installed => self.installed(catalog),
            Page::Search { .. } => View::Search {
                query: self.query.clone(),
                apps: Vec::new(),
                empty: Some(Empty {
                    title: "No apps found".to_owned(),
                    text: format!("Nothing on Flathub matches “{}”.", self.query.trim()),
                }),
            },
        }
    }

    fn search_ids(&self, query: &str, catalog: &Catalog) -> Vec<String> {
        match &self.results {
            Some((cached, ids)) if cached == query => ids.clone(),
            _ => catalog
                .search(query)
                .into_iter()
                .map(|app| app.id().to_owned())
                .collect(),
        }
    }

    fn explore(&self, catalog: &Catalog, now: i64) -> View {
        let updates = self
            .updates
            .iter()
            .filter_map(|id| catalog.get(id))
            .map(|app| self.card(app))
            .collect();
        let yours = self
            .feed
            .iter()
            .filter(|id| self.installed.contains_key(*id))
            .take(YOURS)
            .filter_map(|id| catalog.get(id))
            .filter_map(|app| self.news(app, now))
            .collect();
        let ids: Vec<String> = self.feed.iter().take(FEED).cloned().collect();
        let feed_empty = ids
            .is_empty()
            .then(|| "No app in the catalogue has release notes yet.".to_owned());
        let news = ids
            .iter()
            .filter_map(|id| catalog.get(id))
            .filter_map(|app| self.news(app, now))
            .collect();
        let idle = self.doing.is_none() && self.place.is_some();
        View::Explore {
            categories: self.categories(),
            catalog_text: match catalog.apps().len() {
                0 => "Flathub's catalogue has no apps.".to_owned(),
                count => format!("{count} apps on Flathub"),
            },
            updates,
            updates_text: match self.updates.len() {
                1 => "1 app has an update waiting".to_owned(),
                n => format!("{n} apps have an update waiting"),
            },
            update_all_enabled: idle,
            yours,
            news,
            feed_note:
                "The newest releases of Flathub's apps, with what their developers say changed."
                    .to_owned(),
            feed_empty,
        }
    }

    fn category(&self, catalog: &Catalog, id: &str, section: Option<&str>) -> View {
        let Some(category) = category_from_id(id) else {
            return View::Category {
                id: id.to_owned(),
                title: id.to_owned(),
                description: String::new(),
                sections: Vec::new(),
                section: section.map(str::to_owned),
                apps: Vec::new(),
            };
        };
        let sections = catalog
            .sections(category, 3)
            .into_iter()
            .map(|(id, count)| Section {
                title: derisk_store::category::section_name(&id),
                id,
                count,
            })
            .collect();
        let apps = catalog
            .in_category(category, section)
            .map(|app| self.card(app))
            .collect();
        View::Category {
            id: category_id(category).to_owned(),
            title: category.name().to_owned(),
            description: format!("{} apps", catalog.count(category)),
            sections,
            section: section.map(str::to_owned),
            apps,
        }
    }

    fn app_page(&self, catalog: &Catalog, id: &str, now: i64) -> AppPage {
        let app = catalog.get(id);
        let present = app.is_some();
        let installed = self.installed.get(id);
        let update = self.updates.iter().any(|update| update == id);
        let said = self.said.get(id);
        let (reviews_state, reviews_note, reviews_error, ratings, reviews) = match said {
            Some(Said::Ready(said)) => (
                "ready".to_owned(),
                said.ratings
                    .is_none()
                    .then(|| "Nobody has rated it yet.".to_owned()),
                None,
                said.ratings.as_ref().map(ratings_view),
                said.reviews
                    .iter()
                    .map(|review| self.review(review, now))
                    .collect(),
            ),
            Some(Said::Failed(error)) => (
                "failed".to_owned(),
                Some("Ratings and reviews could not be read just now.".to_owned()),
                Some(error.clone()),
                None,
                Vec::new(),
            ),
            Some(Said::Asked) | None => (
                "asked".to_owned(),
                Some("Reading what people say…".to_owned()),
                None,
                None,
                Vec::new(),
            ),
        };
        let confirm_remove = self.confirming(id);
        let actions = self.actions(app, installed, update, confirm_remove);
        let missing = (!present).then(|| Empty {
            title: "No such app".to_owned(),
            text: format!("{id} is not in Flathub's catalogue."),
        });
        let empty = App::new(empty_component(id));
        let app = app.unwrap_or(&empty);
        let confirm_text = confirm_remove.then(|| {
            format!(
                "Remove {}? Its data stays until you remove that too.",
                app.component.name
            )
        });
        let mut releases: Vec<ReleaseView> = app
            .component
            .releases
            .iter()
            .filter(|release| !release.development)
            .map(|release| ReleaseView {
                title: release_title(release),
                version: release.version.clone(),
                date: release.timestamp.map(date).unwrap_or_default(),
                notes: blocks(&release.notes),
                empty_text: release
                    .notes
                    .is_empty()
                    .then(|| "No release notes.".to_owned()),
            })
            .collect();
        let latest = if releases.is_empty() {
            None
        } else {
            Some(releases.remove(0))
        };
        let details = if present {
            let mut details = Vec::new();
            let mut row = |label: &str, value: &str| {
                if !value.is_empty() {
                    details.push(DetailRow {
                        label: label.to_owned(),
                        value: value.to_owned(),
                    });
                }
            };
            row("App ID", &app.component.id);
            row("Licence", &app.component.license);
            if let Some(installed) = installed {
                row("Installed", &installed.version);
                let place = match self.machine() {
                    Some(machine) => format!("In the {machine} machine"),
                    None if installed.installation == "user" => "For you".to_owned(),
                    None => "For everyone on this computer".to_owned(),
                };
                row("Where", &place);
            }
            details
        } else {
            Vec::new()
        };
        AppPage {
            id: app.id().to_owned(),
            name: app.component.name.clone(),
            summary: app.component.summary.clone(),
            developer: app.component.developer.clone(),
            icon: app.component.icon.as_ref().map(|(file, _)| file.clone()),
            installed: installed.is_some(),
            update,
            verified: app.component.verified,
            description: blocks(&app.component.description),
            latest,
            earlier: releases,
            license: app.component.license.clone(),
            details,
            missing,
            links: app
                .component
                .urls
                .iter()
                .filter_map(|(kind, url)| {
                    Some(LinkView {
                        name: link_name(kind)?.to_owned(),
                        url: url.clone(),
                    })
                })
                .collect(),
            categories: app
                .categories
                .iter()
                .map(|category| CategoryLink {
                    id: category_id(*category).to_owned(),
                    title: category.name().to_owned(),
                })
                .collect(),
            actions,
            confirm_text,
            confirm_remove,
            ratings,
            reviews,
            reviews_state,
            reviews_note,
            reviews_error,
        }
    }

    fn actions(
        &self,
        app: Option<&App>,
        installed: Option<&Installed>,
        update: bool,
        confirm_remove: bool,
    ) -> Vec<ActionView> {
        let idle = self.doing.is_none() && self.place.is_some();
        if confirm_remove {
            return vec![
                ActionView {
                    action: Action::Remove,
                    label: "Remove".to_owned(),
                    enabled: true,
                    destructive: true,
                    outline: false,
                    tooltip: None,
                },
                ActionView {
                    action: Action::CancelRemove,
                    label: "Cancel".to_owned(),
                    enabled: true,
                    destructive: false,
                    outline: true,
                    tooltip: None,
                },
            ];
        }
        if app.is_none() {
            return Vec::new();
        }
        match installed {
            None => {
                let label = match self.machine() {
                    Some(machine) => format!("Install in {machine}"),
                    None => "Install".to_owned(),
                };
                vec![ActionView {
                    action: Action::Install,
                    label,
                    enabled: idle,
                    destructive: false,
                    outline: false,
                    tooltip: None,
                }]
            }
            Some(_) => {
                let mut actions = vec![ActionView {
                    action: Action::Open,
                    label: "Open".to_owned(),
                    enabled: idle,
                    destructive: false,
                    outline: false,
                    tooltip: None,
                }];
                if update {
                    actions.push(ActionView {
                        action: Action::Update,
                        label: "Update".to_owned(),
                        enabled: idle,
                        destructive: false,
                        outline: true,
                        tooltip: None,
                    });
                }
                actions.push(ActionView {
                    action: Action::ConfirmRemove,
                    label: "Remove".to_owned(),
                    enabled: idle,
                    destructive: false,
                    outline: true,
                    tooltip: None,
                });
                actions
            }
        }
    }

    fn installed(&self, catalog: &Catalog) -> View {
        let name = |id: &str| {
            catalog
                .get(id)
                .map_or_else(|| id.to_owned(), |app| app.component.name.clone())
        };
        let mut rows: Vec<InstalledRow> = self
            .installed
            .values()
            .map(|installed| {
                let app = catalog.get(&installed.id);
                let version = if installed.version.is_empty() {
                    installed.branch.clone()
                } else {
                    installed.version.clone()
                };
                let update = self.updates.iter().any(|id| id == &installed.id);
                InstalledRow {
                    card: match app {
                        Some(app) => self.card(app),
                        None => Card {
                            id: installed.id.clone(),
                            name: installed.id.clone(),
                            summary: String::new(),
                            developer: String::new(),
                            icon: None,
                            installed: true,
                            update,
                            verified: false,
                            mark: self.mark(true, update),
                        },
                    },
                    version,
                    branch: installed.branch.clone(),
                    installation: installed.installation.clone(),
                    update,
                }
            })
            .collect();
        rows.sort_by_cached_key(|row| name(&row.card.id).to_lowercase());
        let idle = self.doing.is_none() && self.place.is_some();
        let empty = self.installed.is_empty().then(|| {
            if self.doing.is_some() {
                Empty {
                    title: "Looking…".to_owned(),
                    text: String::new(),
                }
            } else {
                Empty {
                    title: "No apps from Flathub yet".to_owned(),
                    text: "Explore finds some.".to_owned(),
                }
            }
        });
        View::Installed {
            apps: rows,
            updates: self.updates.len(),
            updates_text: match self.updates.len() {
                1 => "1 app has an update waiting".to_owned(),
                n => format!("{n} apps have an update waiting"),
            },
            update_all_enabled: idle,
            empty,
        }
    }

    fn card(&self, app: &App) -> Card {
        let installed = self.installed.contains_key(app.id());
        let update = self.updates.iter().any(|id| id == app.id());
        Card {
            id: app.id().to_owned(),
            name: app.component.name.clone(),
            summary: app.component.summary.clone(),
            developer: app.component.developer.clone(),
            icon: app.component.icon.as_ref().map(|(file, _)| file.clone()),
            installed,
            update,
            verified: app.component.verified,
            mark: self.mark(installed, update),
        }
    }

    /// A card's mark: an update first, then being installed.
    fn mark(&self, installed: bool, update: bool) -> Option<String> {
        if update {
            Some("Update ready".to_owned())
        } else if installed {
            Some("Installed".to_owned())
        } else {
            None
        }
    }

    fn news(&self, app: &App, now: i64) -> Option<NewsItem> {
        let release = app
            .component
            .releases
            .iter()
            .find(|release| !release.development && !release.notes.is_empty())?;
        let when = release
            .timestamp
            .map(|then| ago(now, then))
            .unwrap_or_default();
        let version = if release.version.is_empty() {
            "New release".to_owned()
        } else {
            format!("Version {}", release.version)
        };
        let line = if when.is_empty() {
            version
        } else {
            format!("{version} · {when}")
        };
        Some(NewsItem {
            id: app.id().to_owned(),
            name: app.component.name.clone(),
            icon: app.component.icon.as_ref().map(|(file, _)| file.clone()),
            version: if release.version.is_empty() {
                "New release".to_owned()
            } else {
                release.version.clone()
            },
            when,
            line,
            notes: blocks(&release.notes).into_iter().take(4).collect(),
        })
    }

    fn review(&self, review: &Review, now: i64) -> ReviewView {
        let mut by = vec![if review.author.is_empty() {
            "Someone".to_owned()
        } else {
            review.author.clone()
        }];
        by.push(ago(now, review.date));
        if !review.version.is_empty() {
            by.push(format!("version {}", review.version));
        }
        ReviewView {
            summary: review.summary.clone(),
            text: review.text.clone(),
            stars: review.stars,
            author: review.author.clone(),
            by: by.join(" · "),
            when: ago(now, review.date),
            version: review.version.clone(),
        }
    }

    fn name(&self, id: &str) -> String {
        self.catalog
            .as_ref()
            .and_then(|catalog| catalog.get(id))
            .map_or_else(|| id.to_owned(), |app| app.component.name.clone())
    }

    /// The machine apps install into, or `None` for this computer.
    fn machine(&self) -> Option<&str> {
        self.place.as_ref().and_then(|place| place.as_deref())
    }
}

/// A unified search row for a category.
fn category_row(category: NavCategory) -> FindRow {
    FindRow {
        kind: FindKind::Category,
        title: category.title,
        detail: category.count_text,
        page: Some(Page::Category {
            category: category.id.clone(),
            section: None,
        }),
        action: None,
        id: Some(category.id),
    }
}

/// How long ago `then` was, the way a person says it.
pub fn ago(now: i64, then: i64) -> String {
    derisk_store::ago(now, then)
}

/// A day as `17 October 2026`, in UTC.
pub fn date(timestamp: i64) -> String {
    derisk_store::date(timestamp)
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs() as i64)
}

fn encode_icon(image: &ColorImage) -> Option<String> {
    let width = u32::try_from(image.size[0]).ok()?;
    let height = u32::try_from(image.size[1]).ok()?;
    let bytes: Vec<u8> = image
        .pixels
        .iter()
        .flat_map(|pixel| pixel.to_srgba_unmultiplied())
        .collect();
    let rgba = image::RgbaImage::from_raw(width, height, bytes)?;
    let mut png = Cursor::new(Vec::new());
    rgba.write_to(&mut png, image::ImageFormat::Png).ok()?;
    let encoded = STANDARD.encode(png.into_inner());
    Some(format!("data:image/png;base64,{encoded}"))
}

/// A release's version and date, as one line.
fn release_title(release: &Release) -> String {
    let mut title = if release.version.is_empty() {
        "Release".to_owned()
    } else {
        format!("Version {}", release.version)
    };
    if let Some(timestamp) = release.timestamp {
        title.push_str(" · ");
        title.push_str(&date(timestamp));
    }
    title
}

fn blocks(blocks: &[Block]) -> Vec<BlockView> {
    blocks
        .iter()
        .map(|block| BlockView {
            kind: match block {
                Block::Paragraph(_) => "paragraph",
                Block::Item(_) => "item",
            }
            .to_owned(),
            text: block.text().to_owned(),
        })
        .collect()
}

fn ratings_view(ratings: &Ratings) -> RatingsView {
    let average = ratings.average().unwrap_or_default();
    RatingsView {
        average,
        total: ratings.total(),
        stars: ratings.stars,
        stars_text: stars(average),
    }
}

fn link_name(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "homepage" => "Website",
        "bugtracker" => "Report a problem",
        "help" => "Help",
        "faq" => "Questions",
        "donation" => "Donate",
        "translate" => "Translate",
        "contribute" => "Contribute",
        "vcs-browser" => "Source code",
        "contact" => "Contact",
        _ => return None,
    })
}

fn empty_component(id: &str) -> derisk_store::appstream::Component {
    derisk_store::appstream::Component {
        id: id.to_owned(),
        kind: derisk_store::appstream::Kind::Desktop,
        name: id.to_owned(),
        summary: String::new(),
        description: Vec::new(),
        developer: String::new(),
        license: String::new(),
        categories: Vec::new(),
        keywords: Vec::new(),
        icon: None,
        releases: Vec::new(),
        urls: Vec::new(),
        verified: false,
        bundle: None,
        launchable: None,
    }
}
