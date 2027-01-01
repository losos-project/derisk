use super::*;

#[test]
fn a_files_row_has_the_icon_of_its_name() {
    for (icon, title, wanted) in [
        ("text-x-generic", "Plan.md", FileKind::Named("Plan.md")),
        ("folder", "Notes", FileKind::Folder),
        ("text-x-script", "src/main.rs", FileKind::Named("main.rs")),
        ("folder-remote", "Trip.mp4", FileKind::Named("Trip.mp4")),
    ] {
        let entry = Entry::new(Category::File, icon, title, Vec::new());
        assert_eq!(Session::file_kind(&entry), wanted, "{title}");
    }
}
