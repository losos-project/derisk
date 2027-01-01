//! One row of the palette, and whether this machine can carry it out.

use derisk_plugin::palette::Category;
use tracing::warn;

use super::group::{Group, Place};
use crate::notification_stack::centre::Order;
use derisk_actions::{action::Action, systemd::SessionOp};

/// One thing the palette can do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// Kind of entry.
    pub category: Category,
    /// Main text.
    pub title: String,
    /// Secondary text (app summary, window title, path, ...).
    pub detail: String,
    /// Extra search terms, not shown.
    pub keywords: String,
    /// The symbolic icon (see `derisk_shell_ui::icons`); for app rows, which show
    /// the app's own icon, the glyph standing in when no theme has it.
    pub icon: String,
    /// Keyboard shortcut hint, if the command has one.
    pub shortcut: Option<String>,
    /// What choosing the entry does.
    pub actions: Vec<Action>,
    /// Ends the session or loses work: needs a second Enter.
    pub confirm: bool,
    /// The rows it opens, for one that stands for several.
    pub group: Option<Group>,
    place: Place,
}

impl Entry {
    /// An entry running `actions`, with no detail, keywords or shortcut.
    pub fn new(
        category: Category,
        icon: &str,
        title: impl Into<String>,
        actions: Vec<Action>,
    ) -> Self {
        Self {
            category,
            title: title.into(),
            detail: String::new(),
            keywords: String::new(),
            icon: icon.to_owned(),
            shortcut: None,
            actions,
            confirm: false,
            group: None,
            place: Place::Alone,
        }
    }

    /// Sets the secondary text.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = detail.into();
        self
    }

    /// Sets extra search terms.
    #[must_use]
    pub fn keywords(mut self, keywords: impl Into<String>) -> Self {
        self.keywords = keywords.into();
        self
    }

    /// Sets the shortcut hint.
    #[must_use]
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Whether choosing this entry hibernates the machine.
    #[must_use]
    pub fn hibernates(&self) -> bool {
        self.actions.iter().any(|a| {
            matches!(
                a,
                Action::Session {
                    op: SessionOp::Hibernate,
                    ..
                }
            )
        })
    }

    /// Whether choosing this entry offers to report a problem.
    #[must_use]
    pub fn reports(&self) -> bool {
        self.actions.iter().any(|a| {
            matches!(
                a,
                Action::ReportUnit { .. }
                    | Action::ReportWindow { .. }
                    | Action::ReportStuck { .. }
            )
        })
    }

    /// Whether this machine can carry the entry out, by `can`.
    #[must_use]
    pub fn possible(&self, can: Can) -> bool {
        (can.hibernate || !self.hibernates()) && (can.report || !self.reports())
    }

    /// The key [`History`](super::History) remembers this entry by.
    #[must_use]
    pub fn key(&self) -> String {
        if let Some(group) = &self.group {
            return group.key();
        }
        format!("{:?}:{}:{}", self.category, self.title, self.detail)
    }

    /// What it asks of the notification centre.
    #[must_use]
    pub fn order(&self) -> Option<Order> {
        self.actions.first().and_then(Order::of)
    }

    /// The same one, standing to the rows around it like this.
    pub(super) fn placed(self, place: Place) -> Self {
        Self { place, ..self }
    }

    /// How it stands to the rows around it.
    #[must_use]
    pub const fn place(&self) -> Place {
        self.place
    }

    /// What there is to say about it under the row of the group called
    /// `group`: its detail without that name and its own.
    #[must_use]
    pub fn detail_within(&self, group: &str) -> &str {
        if self.detail == group {
            return "";
        }
        let detail = self.detail.strip_prefix(group);
        let detail = detail.and_then(|rest| rest.strip_prefix(" · "));
        let detail = detail.unwrap_or(&self.detail);
        let path = detail.strip_suffix(&self.title);
        path.and_then(|path| path.strip_suffix(" › "))
            .unwrap_or(detail)
    }

    /// A plugin's row with its actions parsed, or `None` when one does not
    /// parse. A row that logs out, reboots or powers off asks for a second
    /// Enter whatever the plugin said.
    #[must_use]
    pub fn from_plugin(row: derisk_plugin::palette::Entry) -> Option<Self> {
        let actions = row
            .actions
            .iter()
            .map(|a| serde_json::from_str::<Action>(a))
            .collect::<Result<Vec<_>, _>>()
            .inspect_err(|e| warn!(title = row.title, "palette row dropped: {e}"))
            .ok()?;
        let destructive = actions
            .iter()
            .any(|a| matches!(a, Action::Session { op, .. } if op.is_destructive()));
        Some(Self {
            category: row.category,
            title: row.title,
            detail: row.detail,
            keywords: row.keywords,
            icon: row.icon,
            shortcut: row.shortcut,
            actions,
            confirm: row.confirm || destructive,
            group: None,
            place: Place::Alone,
        })
    }
}

/// What this machine can do that not every one can: the catalog leaves
/// out rows for the rest.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Can {
    /// Hibernate, as logind says.
    pub hibernate: bool,
    /// Report a problem, when a reporter says where reports go.
    pub report: bool,
}
