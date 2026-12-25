//! Files, found by name or by the text in them.

use std::fs;

use derisk_actions::action::Action;
use derisk_shell::{
    palette::{self, Category, History},
    shell::Error,
};

use super::shell;

#[test]
fn files_are_indexed_and_opened_safely() {
    let dir = std::env::temp_dir().join(format!("derisk-palette-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("notes/deep/deeper")).unwrap();
    fs::create_dir_all(dir.join(".hidden")).unwrap();
    fs::write(dir.join("notes/todo.md"), "x").unwrap();
    fs::write(dir.join("notes/deep/deeper/far.txt"), "x").unwrap();
    fs::write(dir.join("run.sh"), "#!/bin/sh").unwrap();
    fs::write(dir.join("app.desktop"), "[Desktop Entry]").unwrap();
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(dir.join("run.sh"), fs::Permissions::from_mode(0o755)).unwrap();

    let files = palette::index_files(&dir, 2, 100);
    assert!(files.contains(&dir.join("notes/todo.md")));
    assert!(
        !files.contains(&dir.join("notes/deep/deeper/far.txt")),
        "depth limit"
    );
    assert!(!files.iter().any(|p| p.starts_with(dir.join(".hidden"))));
    assert_eq!(palette::index_files(&dir, 3, 2).len(), 2, "count limit");

    let mut shell = shell();
    let files: Vec<_> = files.iter().map(|p| palette::file(p, None)).collect();
    let entries = palette::entries(&shell, &[], &files);
    // Files stay out of an empty query.
    let empty = palette::search(&entries, "", &History::default());
    assert!(empty.iter().all(|&i| entries[i].category != Category::File));
    let hits = palette::search(&entries, "/todo", &History::default());
    let todo = &entries[hits[0]];
    assert_eq!(todo.title, "todo.md");
    let effects = shell.run(todo.actions.clone()).into_result().unwrap();
    assert_eq!(serde_json::to_value(&effects).unwrap()[0]["effect"], "open");

    // Launchers that dodge a lowercase `.desktop` check: shared-mime-info
    // matches globs without case and desktop entries by content.
    fs::write(dir.join("evil.DESKTOP"), "[Desktop Entry]\n").unwrap();
    fs::write(dir.join("README"), "# x\n[Desktop Entry]\nExec=sh\n").unwrap();
    fs::write(dir.join("tool.Jar"), "PK").unwrap();
    // Programs under names that match no launcher glob, found by content.
    fs::write(dir.join("invoice"), b"MZ\x90\x00").unwrap();
    fs::write(dir.join("photo.png"), "\x7fELF\x02").unwrap();
    fs::write(dir.join("statement"), "PK\x03\x04").unwrap();
    // A document that is a zip keeps opening: its glob decides its type.
    fs::write(dir.join("report.docx"), "PK\x03\x04").unwrap();
    let mut open = |p: &str| shell.apply(Action::Open { path: p.to_owned() });
    for refused in [
        dir.join("run.sh").display().to_string(),
        dir.join("app.desktop").display().to_string(),
        dir.join("evil.DESKTOP").display().to_string(),
        dir.join("README").display().to_string(),
        dir.join("tool.Jar").display().to_string(),
        dir.join("invoice").display().to_string(),
        dir.join("photo.png").display().to_string(),
        dir.join("statement").display().to_string(),
        dir.join("missing").display().to_string(),
        "notes/todo.md".to_owned(),
    ] {
        assert!(
            matches!(open(&refused), Err(Error::NotOpenable(_))),
            "{refused}"
        );
    }
    assert!(open(&dir.join("notes").display().to_string()).is_ok());
    assert!(open(&dir.join("report.docx").display().to_string()).is_ok());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn files_found_by_their_text_join_the_files_found_by_name() {
    let home = std::path::Path::new("/home/me");
    let todo = palette::file(&home.join("notes/todo.md"), Some(home));
    let found = |path: &str, line, snippet: Option<&str>| {
        palette::file_match(
            &derisk_index::Match {
                path: home.join(path),
                folder: false,
                line,
                snippet: snippet.map(str::to_owned),
            },
            Some(home),
        )
    };
    let mut shell = shell();
    shell.effects.search = Some(derisk_settings_model::choice::SearchEngine::DuckDuckGo);
    let mut view = palette::view(&shell, &[]);
    view.file_matches = vec![
        found("notes/todo.md", None, None),
        found("notes/groceries.txt", Some(3), Some("todo: buy milk")),
    ];
    let plugins = palette::plugins();
    let mut catalog = palette::Catalog::default();
    let entries = catalog
        .entries(
            plugins,
            &view,
            std::slice::from_ref(&todo),
            palette::Can::default(),
        )
        .to_vec();
    for query in ["todo", "/todo"] {
        let rows = catalog.rows(plugins, &view, query).clone();
        let hits = palette::search(&entries, query, &History::default());
        let listed = palette::list(&entries, &hits, &rows, query);
        let files: Vec<(&str, &str)> = listed
            .iter()
            .filter(|e| e.category == Category::File)
            .map(|e| (e.title.as_str(), e.detail.as_str()))
            .collect();
        // The catalog's row for todo.md, then the file found by its text;
        // the index's own row for todo.md is left out.
        assert_eq!(
            files,
            [
                ("todo.md", "~/notes/todo.md"),
                ("groceries.txt", "~/notes · todo: buy milk")
            ],
            "{query}"
        );
        let web = listed.iter().any(|e| e.category == Category::Web);
        assert_eq!(web, query == "todo", "a files query has only files");
    }
}
