//! What the editor says over the text.

use derisk_gpui_kit::frame::Frame;
use derisk_words::t;
use gpui::{Context, Div};

use super::Editor;

impl Editor {
    /// The document's icon and name, and under it whether it is saved, where
    /// the cursor is and how often what is looked for is in it.
    pub(super) fn header(&self, phone: bool, cx: &Context<Self>) -> Div {
        let document = &self.app.document;
        // The address box says where a saved one is.
        let unsaved = document.path().is_none().then(|| t!("Not saved yet"));
        let said = if document.is_dirty() {
            t!("Unsaved changes")
        } else {
            let status = self.app.status().filter(|_| self.app.error().is_none());
            status.unwrap_or_default()
        };
        let (line, column) = document.line_column(self.app.cursor);
        let lines = document.text.lines().count().max(1);
        let place = t!(
            "Line %{line} of %{lines}, column %{column}",
            line,
            lines,
            column
        );
        let found = self.app.matches().map(|count| match count {
            1 => t!("1 match").to_owned(),
            count => t!("%{count} matches", count),
        });
        let unsaved = unsaved.unwrap_or_default().to_owned();
        let facts = [unsaved, said.to_owned(), place, found.unwrap_or_default()];
        let title = Frame::file_title(cx, &self.glyphs, &document.name());
        Frame::header(cx, phone, title, Frame::facts(facts), Vec::new())
    }
}
