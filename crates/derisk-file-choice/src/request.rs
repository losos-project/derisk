//! What the app asks.

use serde::{Deserialize, Serialize};

/// What is to be picked.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub enum What {
    /// A file that is there.
    #[default]
    File,
    /// One or more of them.
    Files,
    /// A folder.
    Folder,
    /// One or more of them.
    Folders,
    /// The name and the folder of a file to write.
    Save,
}

impl What {
    /// Whether folders are picked, not files.
    #[must_use]
    pub const fn is_folder(self) -> bool {
        matches!(self, Self::Folder | Self::Folders)
    }

    /// Whether several can be picked.
    #[must_use]
    pub const fn is_several(self) -> bool {
        matches!(self, Self::Files | Self::Folders)
    }
}

/// Which files a [`Filter`] lets through.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum Rule {
    /// Those whose name fits a pattern, such as `*.png`.
    Name(String),
    /// Those of a type, such as `image/png` or `image/*`.
    Type(String),
}

/// A kind of files the app can use.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct Filter {
    /// What it is called.
    pub name: String,
    /// What it lets through: whatever fits one of these.
    pub rules: Vec<Rule>,
}

impl Filter {
    /// The filter `name`, which lets through what fits one of `rules`.
    pub fn new(name: impl Into<String>, rules: impl IntoIterator<Item = Rule>) -> Self {
        Self {
            name: name.into(),
            rules: rules.into_iter().collect(),
        }
    }
}

/// Something else the app asks along with the files, such as an encoding.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct Choice {
    /// What the app calls it.
    pub id: String,
    /// What the person reads.
    pub label: String,
    /// The options' IDs and names. Without any it is a box to tick, whose
    /// options are `true` and `false`.
    pub options: Vec<(String, String)>,
    /// The ID of the chosen option.
    pub chosen: String,
}

/// What an app asks for.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct Request {
    /// The window's title.
    pub title: String,
    /// The word on the button that picks; empty for the usual one.
    pub accept: String,
    /// What is to be picked.
    pub what: What,
    /// The kinds of files to choose between; none lets every file through.
    pub filters: Vec<Filter>,
    /// The filter that is on at first, by its place.
    pub filter: usize,
    /// What else is asked.
    pub choices: Vec<Choice>,
    /// The address of the folder to start in, if the app names one.
    pub folder: Option<String>,
    /// The name the file is saved under unless another is typed.
    pub name: String,
}

impl Request {
    /// The request as one line.
    ///
    /// # Errors
    /// When it cannot be written as JSON.
    pub fn line(&self) -> serde_json::Result<String> {
        serde_json::to_string(self)
    }

    /// Reads what [`Request::line`] wrote.
    ///
    /// # Errors
    /// When `line` is no request.
    pub fn read(line: &str) -> serde_json::Result<Self> {
        serde_json::from_str(line)
    }
}
