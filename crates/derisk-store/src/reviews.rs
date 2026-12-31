//! What people say of an app: its star ratings and reviews, from the Open
//! Desktop Ratings Service (ODRS), the one GNOME Software reads too.
//! AppStream catalogues carry no ratings of their own.
//!
//! The store asks only when an app's page opens, and says nothing of who
//! is asking: the user hash ODRS wants (to mark a person's own reviews and
//! votes) is all zeros, as nobody here writes reviews.

mod parse;

use derisk_nearest::Nearest;

pub use parse::{parse_ratings, parse_reviews};

/// The service's API.
pub const ODRS: &str = "https://odrs.gnome.org/1.0/reviews/api";

/// How many reviews an app's page shows.
pub const SHOWN: usize = 5;

/// How many people gave an app each number of stars.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Ratings {
    /// `stars[n]` people gave it `n + 1` stars.
    pub stars: [u32; 5],
}

impl Ratings {
    /// How many people rated it.
    #[must_use]
    pub fn total(&self) -> u32 {
        self.stars.iter().sum()
    }

    /// The mean number of stars, or `None` when nobody rated it.
    #[must_use]
    pub fn average(&self) -> Option<f32> {
        let total = self.total();
        (total > 0).then(|| {
            let sum: u32 = (1..).zip(self.stars).map(|(n, count)| n * count).sum();
            let (sum, total): (f32, f32) = (sum.nearest(), total.nearest());
            sum / total
        })
    }
}

/// `stars` of five as filled and empty stars.
#[must_use]
pub fn stars(stars: f32) -> String {
    let full: usize = stars.round().clamp(0.0, 5.0).nearest();
    format!("{}{}", "★".repeat(full), "☆".repeat(5 - full))
}

/// One person's review.
#[derive(Clone, Debug, PartialEq)]
pub struct Review {
    /// Its one-line summary.
    pub summary: String,
    /// What they wrote.
    pub text: String,
    /// Stars, one to five.
    pub stars: u8,
    /// The name they gave, which may be empty.
    pub author: String,
    /// When, in seconds since 1970.
    pub date: i64,
    /// The app's version they reviewed, which may be empty.
    pub version: String,
}

/// An app's ratings and its most helpful reviews.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reviews {
    /// Its ratings, `None` when nobody rated it.
    pub ratings: Option<Ratings>,
    /// The reviews, most helpful first.
    pub reviews: Vec<Review>,
}

/// The locale ODRS picks reviews by, `en_US` from `en_US.UTF-8`, from the
/// session's language as the catalogue's is.
#[must_use]
pub fn locale(lang: &str) -> String {
    let lang = lang.split(['.', '@']).next().unwrap_or_default();
    if lang.is_empty() || lang == "C" || lang == "POSIX" {
        "en_US".into()
    } else {
        lang.into()
    }
}

/// The body of a fetch for `id`'s reviews in `locale`.
#[must_use]
pub fn fetch_body(id: &str, locale: &str) -> String {
    serde_json::json!({
        "app_id": id,
        "user_hash": "0".repeat(40),
        "locale": locale,
        "distro": "LosOS",
        "version": "unknown",
        "limit": SHOWN,
    })
    .to_string()
}

/// Where reviews come from: [`fetch`], or a stand-in.
pub type Fetch = fn(&str, &str) -> Result<Reviews, String>;

/// Asks ODRS for `id`'s ratings and reviews. It counts what was said of
/// `org.kde.kate` and of `org.kde.kate.desktop` as one, so either will do.
///
/// # Errors
/// When ODRS cannot be reached or its answer cannot be read.
#[cfg(not(target_arch = "wasm32"))]
pub fn fetch(id: &str, locale: &str) -> Result<Reviews, String> {
    use std::time::Duration;

    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(20)))
        .build()
        .into();
    let read = |response: Result<ureq::http::Response<ureq::Body>, ureq::Error>| {
        response
            .map_err(|e| e.to_string())?
            .into_body()
            .read_to_string()
            .map_err(|e| e.to_string())
    };
    let ratings = parse_ratings(&read(agent.get(format!("{ODRS}/ratings/{id}")).call())?)?;
    let reviews = parse_reviews(&read(
        agent
            .post(format!("{ODRS}/fetch"))
            .content_type("application/json")
            .send(fetch_body(id, locale)),
    )?)?;
    Ok(Reviews { ratings, reviews })
}
