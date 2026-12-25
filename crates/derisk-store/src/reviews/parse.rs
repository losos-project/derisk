//! Reading what ODRS answers.

use derisk_nearest::Nearest;
use serde::Deserialize;

use super::{Ratings, Review};

/// The ratings endpoint's answer: `{"star0": .., .., "star5": .., "total": ..}`.
/// `star0` is never given by GNOME Software and is not counted.
///
/// # Errors
/// When `json` is no such answer.
pub fn parse_ratings(json: &str) -> Result<Option<Ratings>, String> {
    #[derive(Deserialize)]
    struct Answer {
        #[serde(default)]
        star1: u32,
        #[serde(default)]
        star2: u32,
        #[serde(default)]
        star3: u32,
        #[serde(default)]
        star4: u32,
        #[serde(default)]
        star5: u32,
    }
    let a: Answer = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let ratings = Ratings {
        stars: [a.star1, a.star2, a.star3, a.star4, a.star5],
    };
    Ok((ratings.total() > 0).then_some(ratings))
}

/// The fetch endpoint's answer: a list of reviews, most helpful first. One
/// that someone reported, or with nothing written, is left out.
///
/// # Errors
/// When `json` is no such answer.
pub fn parse_reviews(json: &str) -> Result<Vec<Review>, String> {
    #[derive(Deserialize)]
    struct Answer {
        #[serde(default)]
        summary: Option<String>,
        #[serde(default)]
        description: Option<String>,
        /// 0 to 100, in steps of 20.
        #[serde(default)]
        rating: u32,
        #[serde(default)]
        user_display: Option<String>,
        #[serde(default)]
        date_created: f64,
        #[serde(default)]
        version: Option<String>,
        #[serde(default)]
        reported: u32,
    }
    let answers: Vec<Answer> = serde_json::from_str(json).map_err(|e| e.to_string())?;
    Ok(answers
        .into_iter()
        .filter(|a| a.reported == 0)
        .filter_map(|a| {
            let text = a.description.unwrap_or_default().trim().to_owned();
            let summary = a.summary.unwrap_or_default().trim().to_owned();
            (!text.is_empty() || !summary.is_empty()).then(|| Review {
                summary,
                text,
                stars: stars_of(a.rating),
                author: a.user_display.unwrap_or_default().trim().to_owned(),
                date: a.date_created.nearest(),
                version: a.version.unwrap_or_default(),
            })
        })
        .collect())
}

/// The stars, one to five, nearest to a `rating` of 0 to 100.
fn stars_of(rating: u32) -> u8 {
    let stars = (rating.min(100) + 10) / 20;
    u8::try_from(stars).unwrap_or(5).max(1)
}
