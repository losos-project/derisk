//! What the editor says over the text.

use derisk_gpui_kit::frame::Frame;
use derisk_words::t;
use gpui::{Context, Div};

use super::Editor;

impl Editor {
    /// The document's icon and name, and under it where it is, whether it is saved,
    /// where the cursor is and how often what is looked for is in it.
    pub(super) fn header(&self, phone: bool, cx: &Context<Self>) -> Div {
        let document = &self.app.document;
        let folder = match document.path() {
            Some(path) => path
                .parent()
                .map_or_else(String::new, |parent| parent.display().to_string()),
            None => t!("Not saved yet").to_owned(),
        };
        let said = if document.is_dirty() {
            t!("Unsaved changes")
        } else {
            let status = self.app.status().filter(|_| self.app.error().is_none());
            status.unwrap_or_default()
        };
        let (line, column) = document.line_column(self.app.cursor);
        let lines = match document.text.lines().count() {
            0 | 1 => t!("1 line").to_owned(),
            count => t!("%{count} lines", count),
        };
        let place = t!(
            "Line %{line}, column %{column} · %{lines}",
            line,
            column,
            lines
        );
        let found = self.app.matches().map(|count| match count {
            1 => t!("1 match").to_owned(),
            count => t!("%{count} matches", count),
        });
        let facts = [folder, said.to_owned(), place, found.unwrap_or_default()];
        let title = Frame::file_title(cx, &self.glyphs, &document.name());
        Frame::header(cx, phone, title, Frame::facts(facts), Vec::new())
    }
}
