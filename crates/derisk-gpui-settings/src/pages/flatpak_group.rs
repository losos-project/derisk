//! One category of permissions, folded under its name.

use gpui::{AnyElement, ParentElement, SharedString};
use mcsapi_components_gpui::Collapsible;

/// The permissions of one category, and how many of them are on.
pub(super) struct Group {
    id: SharedString,
    name: &'static str,
    on: usize,
    all: usize,
    rows: Vec<AnyElement>,
}

impl Group {
    /// The category `name`, for the app called `app`, still empty.
    pub(super) fn new(app: &str, name: &'static str) -> Self {
        Self {
            // Another app's categories start folded again.
            id: format!("{app}-{name}").into(),
            name,
            on: 0,
            all: 0,
            rows: Vec::new(),
        }
    }

    /// Adds the `row` of a permission.
    pub(super) fn push(&mut self, on: bool, row: AnyElement) {
        self.on += usize::from(on);
        self.all += 1;
        self.rows.push(row);
    }

    /// Adds a `line` that is no permission.
    pub(super) fn say(&mut self, line: AnyElement) {
        self.rows.push(line);
    }

    /// The name with how many are on, which opens to the rows.
    pub(super) fn show(self) -> Collapsible {
        let group = Collapsible::new(self.id, self.name);
        let group = if self.all == 0 {
            group
        } else {
            group.detail(format!("{}/{}", self.on, self.all))
        };
        group.children(self.rows)
    }
}
