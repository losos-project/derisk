//! One category of an app's permissions, folded under its name.

use derisk_settings::flatpak::{Key, Permission};
use derisk_words::Words;
use gpui::{AnyElement, IntoElement, ParentElement, SharedString};
use mcsapi_components_gpui::Collapsible;

/// The permissions of one category, and how many of them are on.
pub(super) struct Group {
    id: SharedString,
    name: &'static str,
    files: bool,
    on: usize,
    all: usize,
    rows: Vec<AnyElement>,
}

impl Group {
    /// The category `first` is in, for the app called `app`, still empty.
    pub(super) fn new(app: &str, first: Permission) -> Self {
        Self {
            files: first.key == Key::Filesystems,
            ..Self::named(app, first.group)
        }
    }

    /// The category `name`, for the app called `app`, still empty.
    pub(super) fn named(app: &str, name: &'static str) -> Self {
        Self {
            // Another app's categories start folded again.
            id: format!("{app}-{name}").into(),
            name,
            files: false,
            on: 0,
            all: 0,
            rows: Vec::new(),
        }
    }

    pub(super) fn is(&self, name: &str) -> bool {
        self.name == name
    }

    /// Whether it lists folders.
    pub(super) const fn holds_files(&self) -> bool {
        self.files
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
    pub(super) fn show(self) -> AnyElement {
        let group = Collapsible::new(self.id, Words::of(self.name));
        let group = if self.all == 0 {
            group
        } else {
            group.detail(format!("{}/{}", self.on, self.all))
        };
        group.children(self.rows).into_any_element()
    }
}
