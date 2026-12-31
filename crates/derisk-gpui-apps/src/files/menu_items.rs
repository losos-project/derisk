//! What Files' menus hold: the ones of the top bar and those of a right
//! click.

use gpui::{Action, MenuItem, actions};

use super::Files;

actions!(
    files,
    [
        /// Asks for the name of a new folder.
        NewFolder,
        /// Asks for the name of a new file.
        NewFile,
        /// Asks for the app that opens the selected file.
        OpenWith,
        /// Asks for a new name of what is selected.
        Rename,
        /// Moves what is selected to the trash.
        Trash,
        /// Moves what is selected with the next paste.
        Cut,
        /// Copies what is selected with the next paste.
        Copy,
        /// Puts here what was cut or copied.
        Paste,
        /// Shows and hides hidden files.
        HiddenFiles,
    ]
);

/// The items as they are now. While a dialog is open, none can be picked.
#[derive(Default)]
pub(super) struct Items {
    idle: bool,
    selected: usize,
    has_file: bool,
    has_trash: bool,
    has_copied: bool,
    shows_hidden: bool,
}

impl Items {
    pub(super) fn of(files: &Files) -> Self {
        let Some(browser) = &files.app.browser else {
            return Self::default();
        };
        Self {
            idle: !files.is_asking(),
            selected: browser.selection().len(),
            has_file: files.app.chosen_file().is_some(),
            has_trash: browser.trash().is_some(),
            has_copied: browser.clipboard().is_some(),
            shows_hidden: browser.show_hidden,
        }
    }

    pub(super) fn create(&self) -> [MenuItem; 2] {
        [
            self.item("New folder", NewFolder, true),
            self.item("New file", NewFile, true),
        ]
    }

    pub(super) fn change(&self) -> [MenuItem; 2] {
        [
            self.item("Open with", OpenWith, self.has_file),
            self.item("Rename", Rename, self.selected == 1),
        ]
    }

    pub(super) fn take(&self) -> [MenuItem; 2] {
        [
            self.item("Cut", Cut, self.selected > 0),
            self.item("Copy", Copy, self.selected > 0),
        ]
    }

    pub(super) fn paste(&self) -> MenuItem {
        self.item("Paste", Paste, self.has_copied)
    }

    pub(super) fn trash(&self) -> MenuItem {
        self.item("Move to trash", Trash, self.selected > 0 && self.has_trash)
    }

    pub(super) fn hidden(&self) -> MenuItem {
        self.item("Hidden files", HiddenFiles, true)
            .checked(self.shows_hidden)
    }

    fn item(&self, name: &'static str, action: impl Action, enabled: bool) -> MenuItem {
        MenuItem::action(name, action).disabled(!(self.idle && enabled))
    }
}
