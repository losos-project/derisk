//! What is asked of Wallhaven.

use derisk_words::t;

/// Which pictures come first.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Order {
    /// What fits the words best, or last month's favourites without any.
    #[default]
    Best,
    /// The newest.
    Newest,
    /// Any, others each time.
    Random,
}

impl Order {
    /// Every order, as they are offered.
    #[must_use]
    pub const fn all() -> [Self; 3] {
        [Self::Best, Self::Newest, Self::Random]
    }

    /// Its name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Best => t!("Best"),
            Self::Newest => t!("Newest"),
            Self::Random => t!("Random"),
        }
    }
}

/// A search, one page of it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Search {
    /// What to look for; nothing looks through everything.
    words: String,
    /// What comes first.
    order: Order,
    /// The screen in pixels. No picture is smaller, and all lie or stand as
    /// it does.
    screen: Option<[u32; 2]>,
    /// The page, from 1.
    page: u32,
    /// Which shuffle of [`Order::Random`] the page is of; the answer to the
    /// first page says.
    seed: Option<String>,
}

impl Search {
    /// The first page of a search.
    #[must_use]
    pub const fn new(words: String, order: Order, screen: Option<[u32; 2]>) -> Self {
        Self {
            words,
            order,
            screen,
            page: 1,
            seed: None,
        }
    }

    /// Whether this is the first page.
    #[must_use]
    pub const fn is_first(&self) -> bool {
        self.page == 1
    }

    /// The page after this one, whose answer named `seed`.
    #[must_use]
    pub fn next(&self, seed: Option<&str>) -> Self {
        Self {
            page: self.page + 1,
            seed: seed.map(str::to_owned),
            ..self.clone()
        }
    }

    /// The query of the API's address.
    #[must_use]
    pub fn query(&self) -> Vec<(&'static str, String)> {
        let words = self.words.trim();
        let sorting = match self.order {
            Order::Best if words.is_empty() => "toplist",
            Order::Best => "relevance",
            Order::Newest => "date_added",
            Order::Random => "random",
        };
        // General, anime, people: the last is mostly photos of models.
        let categories = if words.is_empty() { "100" } else { "110" };
        let mut query = vec![
            ("purity", "100".to_owned()),
            ("categories", categories.to_owned()),
            ("sorting", sorting.to_owned()),
            ("page", self.page.to_string()),
        ];
        if !words.is_empty() {
            query.push(("q", words.to_owned()));
        }
        if let Some([width, height]) = self.screen {
            let lies = if width < height {
                "portrait"
            } else {
                "landscape"
            };
            query.push(("atleast", format!("{width}x{height}")));
            query.push(("ratios", lies.to_owned()));
        }
        if let Some(seed) = &self.seed {
            query.push(("seed", seed.clone()));
        }
        query
    }
}
