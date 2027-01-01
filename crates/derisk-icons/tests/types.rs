//! The icons files have by their names.

use std::{fs, path::PathBuf};

use derisk_icons::{FileKind, FileTypes};

/// MIME databases in a folder of their own, removed with it.
struct Databases(PathBuf);

impl Databases {
    fn new(test: &str) -> Self {
        let name = format!("derisk-types-{test}-{}", std::process::id());
        Self(std::env::temp_dir().join(name))
    }

    fn write(&self, file: &str, text: &str) {
        let path = self.0.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn read(&self, folders: &[&str]) -> FileTypes {
        let folders: Vec<_> = folders.iter().map(|name| self.0.join(name)).collect();
        FileTypes::read(&folders)
    }
}

impl Drop for Databases {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn a_name_has_the_type_whose_pattern_fits_best() {
    let databases = Databases::new("fit");
    databases.write(
        "mime/globs2",
        "# A comment\n\
         80:application/vnd.efi.iso:*.iso\n\
         50:application/x-dreamcast-rom:*.iso\n\
         50:application/gzip:*.gz\n\
         50:application/x-compressed-tar:*.tar.gz\n\
         50:text/x-c++src:*.C:cs\n\
         50:text/x-csrc:*.c:cs\n\
         50:text/x-makefile:makefile\n\
         10:text/x-readme:readme*\n\
         50:text/markdown:*.md\n\
         50:application/x-troff-man:*.[1-9]\n\
         no line\n",
    );
    let types = databases.read(&["mime"]);
    for (name, wanted) in [
        ("Holiday.iso", Some("application/vnd.efi.iso")),
        ("data.gz", Some("application/gzip")),
        ("data.tar.gz", Some("application/x-compressed-tar")),
        ("main.C", Some("text/x-c++src")),
        ("main.c", Some("text/x-csrc")),
        ("Makefile", Some("text/x-makefile")),
        ("README", Some("text/x-readme")),
        ("README.md", Some("text/markdown")),
        ("NOTES.MD", Some("text/markdown")),
        ("ls.1", Some("application/x-troff-man")),
        ("Žltý kôň.md", Some("text/markdown")),
        ("md", None),
        ("", None),
    ] {
        assert_eq!(types.of(name), wanted, "{name}");
    }
}

#[test]
fn icons_go_from_the_type_to_its_kind_to_any_file() {
    let databases = Databases::new("icons");
    databases.write(
        "own/globs2",
        "50:text/x-mine:*.md\n50:font/ttf:*.ttf\n50:application/pdf:*.pdf\n",
    );
    databases.write("own/icons", "font/ttf:my-font\n");
    databases.write("usr/globs2", "50:text/markdown:*.md\n50:text/rust:*.rs\n");
    databases.write("usr/generic-icons", "application/pdf:x-office-document\n");
    let types = databases.read(&["own", "usr", "missing"]);
    let icons = |name| types.icons(FileKind::Named(name));
    let any = "text-x-generic";
    assert_eq!(
        icons("a.pdf"),
        ["application-pdf", "x-office-document", any]
    );
    assert_eq!(icons("a.ttf"), ["my-font", "font-x-generic", any]);
    // The person's own types come before the computer's.
    assert_eq!(icons("a.md"), ["text-x-mine", any, any]);
    assert_eq!(icons("a.rs"), ["text-rust", any, any]);
    assert_eq!(icons("a.unknown"), [any]);
    assert_eq!(databases.read(&[]).icons(FileKind::Named("a.md")), [any]);
}

#[test]
fn folders_and_links_have_icons_without_a_database() {
    let types = FileTypes::default();
    assert_eq!(types.icons(FileKind::Folder), ["folder"]);
    assert_eq!(types.icons(FileKind::Link), ["inode-symlink"]);
}

#[test]
fn a_type_is_a_kind_of_its_parents_and_their_families() {
    let databases = Databases::new("families");
    databases.write(
        "mime/subclasses",
        "application/vnd.oasis.opendocument.text application/zip\n\
         application/x-php text/plain\n\
         image/x-round image/x-trip\n\
         image/x-trip image/x-round\n",
    );
    databases.write("mime/aliases", "image/jpg image/jpeg\n");
    let types = databases.read(&["mime"]);
    for (kind, wanted) in [
        ("image/png", "image/png"),
        ("image/png", "image/*"),
        ("image/jpeg", "image/jpg"),
        ("application/vnd.oasis.opendocument.text", "application/zip"),
        ("application/x-php", "text/*"),
        ("text/markdown", "text/plain"),
        ("image/png", "application/octet-stream"),
        ("image/png", "*/*"),
    ] {
        assert!(types.is_a(kind, wanted), "{kind} is {wanted}");
    }
    for (kind, wanted) in [
        ("image/png", "text/plain"),
        ("application/zip", "application/vnd.oasis.opendocument.text"),
        // Each is the other's parent.
        ("image/x-round", "image/png"),
    ] {
        assert!(!types.is_a(kind, wanted), "{kind} is not {wanted}");
    }
}
