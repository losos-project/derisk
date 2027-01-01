//! What tells a file's icon.

/// A file, as far as its icon goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind<'a> {
    /// A folder.
    Folder,
    /// A symbolic link.
    Link,
    /// A file with this name, which says its type.
    Named(&'a str),
}

impl FileKind<'_> {
    /// The symbolic icon that stands in where no theme has a picture.
    #[must_use]
    pub const fn symbol(self) -> &'static str {
        match self {
            Self::Folder => "folder",
            Self::Link => "insert-link",
            Self::Named(_) => "text-x-generic",
        }
    }
}
