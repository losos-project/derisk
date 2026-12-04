//! What the frontend draws: the pages, the cards, the status bar and the
//! sidebar. Every type here crosses to JavaScript, so it is plain data.

use derisk_store::Category as StoreCategory;
use serde::{Deserialize, Serialize};

/// Where the store is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Page {
    /// The front page.
    Explore,
    /// A category, or one of its sections.
    #[serde(rename_all = "camelCase")]
    Category {
        /// The category's stable ID, as [`category_id`] gives it.
        category: String,
        /// The freedesktop section, when one is picked.
        section: Option<String>,
    },
    /// An app's page.
    App {
        /// Its application ID.
        id: String,
    },
    /// The installed apps and their updates.
    Installed,
    /// Search results for a query.
    #[serde(rename_all = "camelCase")]
    Search {
        /// What was typed.
        query: String,
    },
}

/// A category's stable string ID, the lower-case variant name.
pub fn category_id(category: StoreCategory) -> &'static str {
    match category {
        StoreCategory::AudioVideo => "audiovideo",
        StoreCategory::Development => "development",
        StoreCategory::Education => "education",
        StoreCategory::Games => "games",
        StoreCategory::Graphics => "graphics",
        StoreCategory::Internet => "internet",
        StoreCategory::Productivity => "productivity",
        StoreCategory::Science => "science",
        StoreCategory::System => "system",
        StoreCategory::Utilities => "utilities",
    }
}

/// The category a stable string ID names.
pub fn category_from_id(id: &str) -> Option<StoreCategory> {
    StoreCategory::ALL
        .into_iter()
        .find(|category| category_id(*category) == id)
}

/// An app's tile: what a card shows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    /// Its application ID.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its one-line summary.
    pub summary: String,
    /// Who makes it.
    pub developer: String,
    /// The file key of its icon, not the picture itself.
    pub icon: Option<String>,
    /// Whether it is installed.
    pub installed: bool,
    /// Whether an update waits for it.
    pub update: bool,
    /// Whether its developer is verified.
    pub verified: bool,
    /// The mark under its summary: "Update ready", "Installed", or none.
    pub mark: Option<String>,
}

/// A line of the status bar's result, or why it failed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Message {
    /// Whether it went well.
    pub ok: bool,
    /// What to tell the person.
    pub text: String,
}

/// What the status bar shows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    /// Where flatpak runs: the machine's name, or `None` for this computer.
    pub place: Option<String>,
    /// What the worker is doing, while it is.
    pub doing: Option<String>,
    /// How far along it says it is, from 0 to 1.
    pub progress: Option<f32>,
    /// The last line flatpak printed.
    pub line: String,
    /// What the last order did, once it finished.
    pub message: Option<Message>,
    /// What to say when nothing is happening.
    pub idle_text: String,
    /// Whether an order may be sent now: nothing is happening and flatpak's
    /// place is known.
    pub idle: bool,
    /// The action bar's Refresh button.
    pub refresh: ActionView,
}

/// A page's title and what it holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Header {
    /// The title shown at the top of the page.
    pub title: String,
    /// The line under it.
    pub description: String,
}

/// An empty state's title and explanation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Empty {
    /// What the empty state is called.
    pub title: String,
    /// What it explains.
    pub text: String,
}

/// A category in the sidebar.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NavCategory {
    /// Its stable ID.
    pub id: String,
    /// Its title.
    pub title: String,
    /// How many apps it lists.
    pub count: usize,
    /// How many apps it lists, as a line.
    pub count_text: String,
}

/// The sidebar: the categories, the current page and whether Back goes
/// anywhere.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Nav {
    /// The categories with apps in them.
    pub categories: Vec<NavCategory>,
    /// The page being drawn.
    pub page: Page,
    /// Whether the Back history has an entry.
    pub can_go_back: bool,
    /// The installed page's label, with its update count when any wait.
    pub installed_label: String,
}

/// A block of prose, a paragraph or a list item.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlockView {
    /// `paragraph` or `item`.
    pub kind: String,
    /// Its text.
    pub text: String,
}

/// One release on an app's page.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseView {
    /// Its version and date, as one line.
    pub title: String,
    /// Its version.
    pub version: String,
    /// When it came out, as a day.
    pub date: String,
    /// Its notes.
    pub notes: Vec<BlockView>,
    /// What to say when it has no notes.
    pub empty_text: Option<String>,
}

/// One labelled row of an app's details.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetailRow {
    /// What the row names, such as `App ID`.
    pub label: String,
    /// What it says.
    pub value: String,
}

/// A link under an app's details.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkView {
    /// Its name on the page, such as `Website`.
    pub name: String,
    /// Where it goes.
    pub url: String,
}

/// A category an app is in, with the section's title.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryLink {
    /// The category's stable ID.
    pub id: String,
    /// Its title.
    pub title: String,
    /// The app's sections in it, as `category::sections` lists them.
    pub sections: Vec<SectionLink>,
}

/// A section of one of an app's categories, on its page.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SectionLink {
    /// The freedesktop section name.
    pub id: String,
    /// Its title as shown.
    pub title: String,
}

/// A section of a category page.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Section {
    /// The freedesktop section name.
    pub id: String,
    /// Its title as shown.
    pub title: String,
    /// How many apps it has.
    pub count: usize,
}

/// One release in the explore feed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewsItem {
    /// Its application ID.
    pub id: String,
    /// Its name.
    pub name: String,
    /// The file key of its icon.
    pub icon: Option<String>,
    /// The release's version.
    pub version: String,
    /// When it came out, said the way a person says it.
    pub when: String,
    /// Its version and when, as one line.
    pub line: String,
    /// The start of its notes.
    pub notes: Vec<BlockView>,
}

/// What an app's page can ask the store to do.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Action {
    /// Install the app.
    Install,
    /// Open the installed app.
    Open,
    /// Update the app.
    Update,
    /// Ask to remove the app.
    Remove,
    /// Confirm the removal the page asked about.
    ConfirmRemove,
    /// Cancel the removal.
    CancelRemove,
    /// Update every app with a waiting update.
    UpdateAll,
    /// Fetch Flathub's catalogue again.
    Refresh,
}

/// One button a page offers, with how it should look.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionView {
    /// What the button asks the store to do.
    pub action: Action,
    /// Its text.
    pub label: String,
    /// Whether it can be clicked now.
    pub enabled: bool,
    /// Whether it is the dangerous choice.
    pub destructive: bool,
    /// Whether it is drawn as an outline.
    pub outline: bool,
    /// What to say when it is hovered, when anything.
    pub tooltip: Option<String>,
}

/// An app's average rating and its spread.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RatingsView {
    /// The mean number of stars.
    pub average: f32,
    /// How many people rated it.
    pub total: u32,
    /// How many people gave each number of stars, from one to five.
    pub stars: [u32; 5],
    /// The average as filled and empty stars.
    pub stars_text: String,
}

/// One person's review.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewView {
    /// Its one-line summary.
    pub summary: String,
    /// What they wrote.
    pub text: String,
    /// Stars, one to five.
    pub stars: u8,
    /// The name they gave, which may be empty.
    pub author: String,
    /// Who wrote it and when, as one line.
    pub by: String,
    /// When, said the way a person says it.
    pub when: String,
    /// The app's version they reviewed, which may be empty.
    pub version: String,
}

/// An app's page.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppPage {
    /// Its application ID.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its one-line summary.
    pub summary: String,
    /// Who makes it.
    pub developer: String,
    /// The file key of its icon.
    pub icon: Option<String>,
    /// Whether it is installed.
    pub installed: bool,
    /// Whether an update waits for it.
    pub update: bool,
    /// Whether its developer is verified.
    pub verified: bool,
    /// Its long description.
    pub description: Vec<BlockView>,
    /// Its newest release, shown in full.
    pub latest: Option<ReleaseView>,
    /// Its earlier releases, under "Earlier releases".
    pub earlier: Vec<ReleaseView>,
    /// Its licence.
    pub license: String,
    /// Its labelled details, in the order they are shown.
    pub details: Vec<DetailRow>,
    /// The empty state, when no app has this ID.
    pub missing: Option<Empty>,
    /// Its links.
    pub links: Vec<LinkView>,
    /// The categories it is in.
    pub categories: Vec<CategoryLink>,
    /// What its page offers right now.
    pub actions: Vec<ActionView>,
    /// What to ask before removing it, while it waits for confirmation.
    pub confirm_text: Option<String>,
    /// Whether it is waiting for the person to confirm its removal.
    pub confirm_remove: bool,
    /// Its ratings, when it has any.
    pub ratings: Option<RatingsView>,
    /// The reviews to show.
    pub reviews: Vec<ReviewView>,
    /// `asked`, `ready` or `failed`.
    pub reviews_state: String,
    /// What to say about the reviews in each state.
    pub reviews_note: Option<String>,
    /// Why the reviews could not be read, when they could not.
    pub reviews_error: Option<String>,
}

/// One row of the installed page.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledRow {
    /// The app's card.
    pub card: Card,
    /// Its version, or its branch when it names no version.
    pub version: String,
    /// Its branch, `stable` for most.
    pub branch: String,
    /// `system` or `user`.
    pub installation: String,
    /// Whether an update waits for it.
    pub update: bool,
}

/// What a page draws, one variant per kind of page.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum View {
    /// The catalogue is still being read, or could not be.
    #[serde(rename_all = "camelCase")]
    Loading {
        /// What the worker is doing.
        doing: Option<String>,
        /// Why the catalogue could not be read.
        error: Option<String>,
        /// What to say while the catalogue is being read.
        reading: String,
        /// The error's Try again button.
        retry: ActionView,
        /// The error's title and explanation, when there is one.
        empty: Option<Empty>,
    },
    /// The front page.
    #[serde(rename_all = "camelCase")]
    Explore {
        /// The categories with apps in them.
        categories: Vec<NavCategory>,
        /// How many apps Flathub's catalogue has, as a line.
        catalog_text: String,
        /// The apps with updates waiting.
        updates: Vec<Card>,
        /// How many apps have updates waiting, as a line.
        updates_text: String,
        /// Whether Update all can be clicked.
        update_all_enabled: bool,
        /// What is new in the person's apps.
        yours: Vec<NewsItem>,
        /// The newest releases on Flathub.
        news: Vec<NewsItem>,
        /// What the release feed is.
        feed_note: String,
        /// What to say when the feed has no apps.
        feed_empty: Option<String>,
        /// The folder glyph category tiles use, as a PNG data URL tinted
        /// like derisk_icons::paint, or none to draw 🗀.
        folder_icon: Option<String>,
    },
    /// A category, or one of its sections.
    #[serde(rename_all = "camelCase")]
    Category {
        /// The category's stable ID.
        id: String,
        /// Its title.
        title: String,
        /// How many apps it lists, as a line.
        description: String,
        /// Its sections; `All` is shown when there are any.
        sections: Vec<Section>,
        /// The section being shown, or `None` for All.
        section: Option<String>,
        /// The apps to show.
        apps: Vec<Card>,
    },
    /// An app's page.
    App(Box<AppPage>),
    /// The installed apps.
    #[serde(rename_all = "camelCase")]
    Installed {
        /// Its rows, by name.
        apps: Vec<InstalledRow>,
        /// How many of them have an update waiting.
        updates: usize,
        /// How many apps have updates waiting, as a line.
        updates_text: String,
        /// Whether Update all can be clicked.
        update_all_enabled: bool,
        /// The empty state, when there are no installed apps.
        empty: Option<Empty>,
    },
    /// Search results.
    #[serde(rename_all = "camelCase")]
    Search {
        /// What was typed.
        query: String,
        /// The matching apps, best first.
        apps: Vec<Card>,
        /// The empty state, when nothing matched.
        empty: Option<Empty>,
    },
}

/// Everything the frontend asks for at once.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    /// The page's title and description.
    pub header: Header,
    /// The sidebar.
    pub nav: Nav,
    /// The status bar.
    pub status: Status,
    /// The page itself.
    pub view: View,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explore_fields_are_camel_case() {
        let json = serde_json::to_value(View::Explore {
            categories: Vec::new(),
            catalog_text: "5 apps on Flathub".to_owned(),
            updates: Vec::new(),
            updates_text: String::new(),
            update_all_enabled: true,
            yours: Vec::new(),
            news: Vec::new(),
            feed_note:
                "The newest releases of Flathub's apps, with what their developers say changed."
                    .to_owned(),
            feed_empty: None,
            folder_icon: None,
        })
        .unwrap();
        assert_eq!(
            json["feedNote"],
            "The newest releases of Flathub's apps, with what their developers say changed."
        );
        assert_eq!(json["catalogText"], "5 apps on Flathub");
        assert!(json.get("feed_note").is_none());
    }
}
