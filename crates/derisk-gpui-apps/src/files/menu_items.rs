//! What Files' menus hold: the ones of the top bar and those of a right
//! click.

use derisk_files::Browser;
use derisk_words::t;
use gpui::{Action, actions};
use mcsapi_components_gpui::MenuItem;

use super::Files;

actions!(
    files,
    [
        /// Goes to the folder before.
        Back,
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
pub(super) struct Items<'a> {
    files: &'a Files,
}

impl<'a> Items<'a> {
    pub(super) const fn of(files: &'a Files) -> Self {
        Self { files }
    }

    pub(super) fn create(&self) -> [MenuItem; 2] {
        [self.folder(), self.item(t!("New file"), NewFile, true)]
    }

    pub(super) fn folder(&self) -> MenuItem {
        self.item(t!("New folder"), NewFolder, true)
    }

    pub(super) fn change(&self) -> [MenuItem; 2] {
        let has_file = self.files.app.chosen_file().is_some();
        [
            self.item(t!("Open with"), OpenWith, has_file),
            self.item(t!("Rename"), Rename, self.selected() == 1),
        ]
    }

    pub(super) fn take(&self) -> [MenuItem; 2] {
        [
            self.item(t!("Cut"), Cut, self.selected() > 0),
            self.item(t!("Copy"), Copy, self.selected() > 0),
        ]
    }

    pub(super) fn paste(&self) -> MenuItem {
        let copied = self.browser().and_then(Browser::clipboard);
        self.item(t!("Paste"), Paste, copied.is_some())
    }

    pub(super) fn trash(&self) -> MenuItem {
        let has_trash = self.browser().and_then(Browser::trash).is_some();
        self.item(t!("Move to trash"), Trash, self.selected() > 0 && has_trash)
    }

    pub(super) fn back(&self) -> MenuItem {
        let back = self.browser().is_some_and(Browser::can_go_back);
        self.item(t!("Back"), Back, back)
    }

    pub(super) fn hidden(&self) -> MenuItem {
        self.item(t!("Hidden files"), HiddenFiles, true)
            .switch(self.browser().is_some_and(|browser| browser.show_hidden))
    }

    const fn browser(&self) -> Option<&Browser> {
        self.files.app.browser.as_ref()
    }

    fn selected(&self) -> usize {
        self.browser()
            .map_or(0, |browser| browser.selection().len())
    }

    fn item(&self, name: &'static str, action: impl Action, enabled: bool) -> MenuItem {
        let idle = self.browser().is_some() && !self.files.is_asking();
        MenuItem::action(name, action).disabled(!(idle && enabled))
    }
}
