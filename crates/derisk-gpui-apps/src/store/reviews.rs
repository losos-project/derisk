//! An app's ratings and what people wrote about it.

use derisk_store::{
    Said, When,
    reviews::{Ratings, Review, stars},
};
use derisk_words::t;
use gpui::{App, Div, FontWeight, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Measure, Spinner, Tokens};

use super::Store;
use derisk_gpui_kit::frame::Frame;

impl Store {
    /// App `id`'s ratings and reviews.
    pub(super) fn reviews(&self, id: &str, cx: &App) -> Div {
        let part = Frame::group();
        match self.model.said.get(id) {
            None if cfg!(target_arch = "wasm32") => part.child(Frame::note(
                cx,
                t!(
                    "Reviews are read from the Open Desktop Ratings Service, which a browser \
                 cannot reach from here."
                ),
            )),
            None | Some(Said::Asked) => part.child(
                div()
                    .flex()
                    .items_center()
                    .gap(Measure::space(8.0))
                    .child(Spinner::new())
                    .child(Frame::note(cx, t!("Reading what people say…"))),
            ),
            Some(Said::Failed(_)) => {
                part.child(Frame::note(cx, t!("They could not be read just now.")))
            }
            Some(Said::Ready(said)) => {
                let mut part = part.child(match &said.ratings {
                    Some(ratings) => Self::ratings(cx, ratings),
                    None => Frame::note(cx, t!("Nobody has rated it yet.")),
                });
                let now = When::now();
                for review in &said.reviews {
                    part = part.child(Self::review(cx, review, now));
                }
                part
            }
        }
    }

    /// An app's average and how many people gave each number of stars, as
    /// bars in the accent colour.
    fn ratings(cx: &App, ratings: &Ratings) -> Div {
        let total = ratings.total();
        let Some(average) = ratings.average() else {
            return div();
        };
        let count = if total == 1 {
            t!("1 rating").to_owned()
        } else {
            t!("%{total} ratings", total)
        };
        let summary = div()
            .flex()
            .flex_col()
            .child(
                div()
                    .text_size(Measure::text(32.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(format!("{average:.1}")),
            )
            .child(stars(average))
            .child(Frame::note(cx, count));
        // Every count as wide as the longest, so the bars start and end alike.
        let most = ratings.stars.iter().max().copied().unwrap_or_default();
        let count: f32 = most.to_string().chars().map(|_| 8.0).sum();
        let mut bars = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(Measure::space(4.0));
        for n in (1..=5).rev() {
            let votes = ratings.stars[n - 1];
            // In thousandths, which a 16-bit number holds.
            let share = u64::from(votes) * 1000 / u64::from(total.max(1));
            let share = f32::from(u16::try_from(share).unwrap_or(1000)) / 1000.0;
            bars = bars.child(
                div()
                    .flex()
                    .items_center()
                    .gap(Measure::space(8.0))
                    .child(div().w(px(30.0)).flex_none().child(format!("{n} ★")))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .max_w(px(160.0))
                            .child(Frame::meter(cx, share)),
                    )
                    .child(
                        Frame::note(cx, votes.to_string())
                            .flex_none()
                            .min_w(px(count)),
                    ),
            );
        }
        div()
            .flex()
            .gap(Measure::space(16.0))
            .child(summary)
            .child(bars)
    }

    /// One review: its stars and summary, who wrote it and when, and what
    /// they wrote, under a rule from the one before.
    fn review(cx: &App, review: &Review, now: i64) -> Div {
        let who = if review.author.is_empty() {
            t!("Someone")
        } else {
            &review.author
        };
        let mut by = vec![who.to_owned(), When::ago(now, review.date)];
        if !review.version.is_empty() {
            by.push(t!("version %{version}", version = review.version));
        }
        let head = div()
            .flex()
            .flex_wrap()
            .gap(Measure::space(8.0))
            .child(stars(f32::from(review.stars)))
            .children((!review.summary.is_empty()).then(|| {
                div()
                    .min_w_0()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(review.summary.clone())
            }));
        div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .pt(Measure::space(8.0))
            .border_t_1()
            .border_color(Tokens::get(cx).border)
            .child(head)
            .child(Frame::note(cx, by.join(" · ")))
            .children((!review.text.is_empty()).then(|| div().child(review.text.clone())))
    }
}
