//! The code view's tests.

use super::*;

#[test]
fn listing_skips_build_output_and_git() -> Result<()> {
    let dir = tempfile::tempdir().into_diagnostic()?;
    for name in [".git", "target", "src"] {
        fs::create_dir(dir.path().join(name)).into_diagnostic()?;
    }
    fs::write(dir.path().join("Cargo.toml"), "").into_diagnostic()?;
    let mut view = CodeView::default();
    view.set_root(Some(dir.path().to_owned()));
    let names: Vec<_> = view
        .rows()
        .into_iter()
        .map(|row| (row.name, row.is_dir))
        .collect();
    assert_eq!(
        names,
        vec![("src".to_owned(), true), ("Cargo.toml".to_owned(), false)]
    );
    Ok(())
}

#[test]
fn opened_folders_list_their_entries_deeper() -> Result<()> {
    let dir = tempfile::tempdir().into_diagnostic()?;
    fs::create_dir(dir.path().join("src")).into_diagnostic()?;
    fs::write(dir.path().join("src/main.rs"), "").into_diagnostic()?;
    let mut view = CodeView::default();
    view.set_root(Some(dir.path().to_owned()));
    assert_eq!(view.rows().len(), 1);
    view.toggle(&dir.path().join("src"));
    let rows = view.rows();
    assert_eq!((rows.len(), rows[1].depth), (2, 1));
    view.toggle(&dir.path().join("src"));
    assert_eq!(view.rows().len(), 1);
    Ok(())
}

#[test]
fn opening_tracks_unsaved_changes() -> Result<()> {
    let dir = tempfile::tempdir().into_diagnostic()?;
    let path = dir.path().join("main.rs");
    fs::write(&path, "fn main() {}\n").into_diagnostic()?;
    let mut view = CodeView::default();
    view.set_root(Some(dir.path().to_owned()));
    view.open_file(path.clone())?;
    assert!(!view.has_unsaved_changes());
    if let Some(open) = &mut view.open {
        open.text.push_str("// edited\n");
    }
    assert!(view.has_unsaved_changes());
    view.save()?;
    assert!(!view.has_unsaved_changes());
    assert!(
        fs::read_to_string(path)
            .into_diagnostic()?
            .ends_with("// edited\n")
    );
    view.set_root(Some(dir.path().join("elsewhere")));
    assert!(view.open.is_none());
    Ok(())
}

#[test]
fn binary_files_open_read_only() -> Result<()> {
    let dir = tempfile::tempdir().into_diagnostic()?;
    let path = dir.path().join("icon.png");
    fs::write(&path, [0x89, 0x50, 0xff, 0xfe]).into_diagnostic()?;
    let mut view = CodeView::default();
    view.open_file(path)?;
    assert!(
        view.open
            .as_ref()
            .is_some_and(|open| open.read_only.is_some())
    );
    assert!(!view.has_unsaved_changes());
    Ok(())
}
