//! The file chooser: what an app asks for, as Files' picker takes it, and
//! what was picked, as the app is told.
//!
//! This service has no windows, so the picker is `derisk-gpui choose`.

mod picked;

use std::{ffi::OsString, path::Path};

use ashpd::desktop::file_chooser::{
    Choice as AskedChoice, FileFilter, OpenFileOptions, SaveFileOptions, SaveFilesOptions,
};
use derisk_file_choice::{Choice, Filter, Request, Rule, What};
use derisk_words::t;

use crate::files::uri_from_path;

/// An app's request for files.
#[derive(Debug, Default)]
pub struct Chooser {
    request: Request,
    filters: Vec<FileFilter>,
    /// The names of the files that are saved in the folder that is picked.
    names: Vec<OsString>,
}

impl Chooser {
    /// Opening one or several files or folders.
    #[must_use]
    pub fn open(title: &str, options: &OpenFileOptions) -> Self {
        let is_several = options.multiple() == Some(true);
        let what = match (options.directory() == Some(true), is_several) {
            (false, false) => What::File,
            (false, true) => What::Files,
            (true, false) => What::Folder,
            (true, true) => What::Folders,
        };
        Self::new(title, options.accept_label(), what)
            .choices(options.choices())
            .filters(options.filters(), options.current_filter())
            .folder(options.current_folder().map(AsRef::as_ref))
    }

    /// Saving a file.
    #[must_use]
    pub fn save(title: &str, options: &SaveFileOptions) -> Self {
        let file: Option<&Path> = options.current_file().map(AsRef::as_ref);
        let folder = options.current_folder().map(AsRef::as_ref);
        let mut chooser = Self::new(title, options.accept_label(), What::Save)
            .choices(options.choices())
            .filters(options.filters(), options.current_filter())
            .folder(file.and_then(Path::parent).or(folder));
        let old = file.and_then(Path::file_name);
        let name = options.current_name().map(str::to_owned);
        let name = name.or_else(|| Some(old?.to_string_lossy().into_owned()));
        chooser.request.name = name.unwrap_or_default();
        chooser
    }

    /// Saving several files, all in one folder.
    #[must_use]
    pub fn save_several(title: &str, options: &SaveFilesOptions) -> Self {
        let verb = options.accept_label().or(Some(t!("Save")));
        let mut chooser = Self::new(title, verb, What::Folder)
            .choices(options.choices())
            .folder(options.current_folder().map(AsRef::as_ref));
        let names = options.files().iter().map(AsRef::<Path>::as_ref);
        // Only the name counts: the person picks where the files go.
        let names = names.filter_map(Path::file_name);
        chooser.names = names.map(ToOwned::to_owned).collect();
        chooser
    }

    fn new(title: &str, verb: Option<&str>, what: What) -> Self {
        let request = Request {
            title: title.to_owned(),
            accept: verb.map_or_default(Self::without_mnemonic),
            what,
            ..Request::default()
        };
        Self {
            request,
            ..Self::default()
        }
    }

    /// The label without the `_` before the letter that Alt presses it with;
    /// `__` is a real one.
    pub(crate) fn without_mnemonic(label: &str) -> String {
        let parts = label.split("__").map(|part| part.replace('_', ""));
        parts.collect::<Vec<_>>().join("_")
    }

    fn choices(mut self, asked: &[AskedChoice]) -> Self {
        let choices = asked.iter().map(|choice| {
            let pairs = choice.pairs().into_iter();
            let options: Vec<(String, String)> =
                pairs.map(|(id, name)| (id.into(), name.into())).collect();
            // Every choice has an answer, also where the app gives none.
            let chosen = match (choice.initial_selection(), options.first()) {
                ("", Some((first, _))) => first,
                ("", None) => "false",
                (chosen, _) => chosen,
            };
            Choice {
                id: choice.id().to_owned(),
                label: choice.label().to_owned(),
                chosen: chosen.to_owned(),
                options,
            }
        });
        self.request.choices = choices.collect();
        self
    }

    fn filters(mut self, filters: &[FileFilter], current: Option<&FileFilter>) -> Self {
        self.filters = filters.to_vec();
        if filters.is_empty() {
            self.filters.extend(current.cloned());
        }
        let is_current = |filter: &FileFilter| Some(filter) == current;
        let place = self.filters.iter().position(is_current);
        self.request.filter = place.unwrap_or_default();
        let asked = self.filters.iter().map(|filter| {
            let names = filter.pattern_filters().into_iter();
            let types = filter.mimetype_filters().into_iter();
            let names = names.map(|name| Rule::Name(name.to_owned()));
            let types = types.map(|kind| Rule::Type(kind.to_owned()));
            Filter::new(filter.label(), names.chain(types))
        });
        self.request.filters = asked.collect();
        self
    }

    fn folder(mut self, folder: Option<&Path>) -> Self {
        self.request.folder = folder.map(uri_from_path);
        self
    }

    /// What Files' picker is asked.
    #[must_use]
    pub const fn request(&self) -> &Request {
        &self.request
    }
}
