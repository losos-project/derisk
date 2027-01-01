//! Descriptions and release notes: paragraphs, and list items as bullets.

use derisk_store::{
    When,
    appstream::{Block, Release},
};
use derisk_words::t;
use gpui::{App, Div, FontWeight, ParentElement, Styled, div};
use mcsapi_components_gpui::Measure;

use super::Store;
use derisk_gpui_kit::frame::Frame;

impl Store {
    /// At most `at_most` of `blocks`; a feed entry shows the start only.
    pub(super) fn notes(cx: &App, blocks: &[Block], at_most: usize) -> Div {
        let mut column = div().flex().flex_col().gap(Measure::space(6.0));
        for block in blocks.iter().take(at_most) {
            column = column.child(match block {
                Block::Paragraph(text) => div().child(text.clone()),
                Block::Item(text) => div()
                    .flex()
                    .gap(Measure::space(8.0))
                    .child("•")
                    .child(div().flex_1().min_w_0().child(text.clone())),
            });
        }
        if blocks.len() > at_most {
            column = column.child(Frame::note(cx, "…"));
        }
        column
    }

    /// A release on an app's page: its version and date over its notes.
    pub(super) fn release(cx: &App, release: &Release) -> Div {
        let mut title = if release.version.is_empty() {
            t!("Release").to_owned()
        } else {
            t!("Version %{version}", version = release.version)
        };
        if let Some(timestamp) = release.timestamp {
            title.push_str(" · ");
            title.push_str(&When::date(timestamp));
        }
        let notes = if release.notes.is_empty() {
            Frame::note(cx, t!("No release notes."))
        } else {
            Self::notes(cx, &release.notes, usize::MAX)
        };
        div()
            .flex()
            .flex_col()
            .gap(Measure::space(6.0))
            .child(div().font_weight(FontWeight::SEMIBOLD).child(title))
            .child(notes)
    }
}
