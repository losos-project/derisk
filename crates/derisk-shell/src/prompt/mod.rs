//! The command palette while it is open: what is typed, which row is picked,
//! and the requests handed to the assistant. It draws nothing; the host shows
//! it ([`Prompt::rows`], [`Prompt::message`]) and passes on what was pressed.

mod accordion;
mod chat;
mod pick;
mod press;
mod rows;

use crate::{palette, shell::Shell};

pub use chat::Ask;
pub use press::Press;

/// Command palette state. The host fills [`Prompt::apps`], the files
/// ([`Prompt::set_files`]) and what was found for the typed text
/// ([`Prompt::file_search`], [`Prompt::box_search`]); the rest is kept
/// between openings.
#[derive(Default)]
pub struct Prompt {
    /// Installed apps, for the apps plugin.
    pub apps: Vec<palette::App>,
    /// Which of them are another system's, for the groups they are listed in.
    pub groups: palette::Groups,
    /// Indexed files (see [`palette::index_files`]), for the files plugin.
    files: Vec<palette::File>,
    /// What the file index last found. Kept until the answer for newer text
    /// replaces it, so the rows do not blink out and back in on every key.
    file_matches: Vec<palette::FileMatch>,
    /// The plugins' rows, kept until what they read changes.
    catalog: palette::Catalog,
    /// What was chosen before, for ranking.
    pub history: palette::History,
    /// Text to start the next opening with, instead of an empty query.
    pub preset: Option<String>,
    /// Open on the conversation next time instead of the search.
    pub chat_next: bool,
    open: bool,
    chat: bool,
    /// The keys of the groups that are open.
    unfolded: Vec<String>,
    query: String,
    /// Counts the times the text was set from here rather than typed.
    revision: u64,
    picked: pick::Pick,
    /// The row or request a second Enter runs.
    armed: Option<String>,
    message: Option<String>,
    /// The newest turn the person has looked at.
    seen: u64,
    /// The newest turn when the conversation was cleared.
    cleared: u64,
    /// The newest turn when it opened: newer ones animate in.
    opened_turn: u64,
    asks: Vec<Ask>,
    for_model: ForModel,
    /// The newest turn when a request was sent from here: the next one is
    /// that request's, which folds the palette away once it is done.
    asked_after: Option<u64>,
}

/// What the person told the language model since the host last took it.
#[derive(Default)]
struct ForModel {
    /// Whether they allowed each step that asked.
    answers: Vec<bool>,
    /// Whether they stopped it.
    stop: bool,
}

impl Prompt {
    /// Replaces the indexed files. The host re-indexes each time the palette
    /// opens; when nothing changed, the files plugin is not asked again,
    /// which for a full index is the one call long enough to notice.
    pub fn set_files(&mut self, files: Vec<palette::File>) {
        if self.files != files {
            self.files = files;
            self.catalog.files_changed();
        }
    }

    /// Sets what the file index found for the typed text.
    pub fn set_file_matches(&mut self, matches: Vec<palette::FileMatch>) {
        self.file_matches = matches;
    }

    /// Follows the shell: starts over when it opened the palette.
    pub fn follow(&mut self, shell: &Shell) {
        let open = shell.palette_visible();
        if open && !self.open {
            self.start(shell);
        }
        self.open = open;
    }

    fn start(&mut self, shell: &Shell) {
        self.chat = std::mem::take(&mut self.chat_next);
        self.unfolded.clear();
        self.message = None;
        self.asked_after = None;
        self.opened_turn = shell.conversation.last_id().unwrap_or(0);
        self.file_matches.clear();
        self.query.clear();
        self.picked = pick::Pick::Best;
        let preset = self.preset.take().unwrap_or_default();
        self.typed(&preset);
        self.revision += 1;
    }

    /// Takes the field's text. A `?` in front switches to the conversation;
    /// the rest is the request.
    pub fn typed(&mut self, text: &str) {
        let asks = (!self.chat)
            .then(|| text.trim_start().strip_prefix('?'))
            .flatten();
        self.chat |= asks.is_some();
        let text = asks.map_or(text, str::trim_start);
        if self.query == text {
            return;
        }
        text.clone_into(&mut self.query);
        self.picked = pick::Pick::Best;
        self.armed = None;
        if !self.chat {
            self.message = None;
        }
    }

    /// Whether it was open when it last followed the shell.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Whether the palette shows the conversation instead of the search.
    #[must_use]
    pub fn chat(&self) -> bool {
        self.chat
    }

    /// What is typed.
    #[must_use]
    pub fn query(&self) -> &str {
        &self.query
    }

    /// Changes when the field has to take over [`Prompt::query`].
    #[must_use]
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// The line under the rows: what a second Enter does, or what went wrong.
    #[must_use]
    pub fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }
}
