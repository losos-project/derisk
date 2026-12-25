//! The web app manifest and the plugins' starter crates.

use super::*;

#[test]
fn wasm_apps_get_a_pwa_manifest_starting_at_root() -> miette::Result<()> {
    let mut setup = todo();
    assert_eq!(setup.pwa_manifest(), None);
    setup.wasm = true;
    setup.metadata.summary = "Keeps track of things".into();
    let manifest = setup
        .pwa_manifest()
        .ok_or_else(|| miette::miette!("no manifest"))?;
    assert_eq!(manifest["name"], "Todo App");
    assert_eq!(manifest["short_name"], "Todo App");
    assert_eq!(manifest["start_url"], "/");
    assert_eq!(manifest["display"], "standalone");
    assert_eq!(manifest["description"], "Keeps track of things");
    assert_eq!(manifest["icons"].as_array().map(Vec::len), Some(3));
    assert!(setup.prompt().contains(PWA_MANIFEST));
    setup.metadata.pwa = false;
    assert_eq!(setup.pwa_manifest(), None);
    assert!(!setup.prompt().contains(PWA_MANIFEST));
    Ok(())
}

#[test]
fn plugin_templates_take_the_answers() {
    let mut setup = todo();
    setup.palette_plugin = true;
    setup.widget_plugin = true;
    setup.metadata.display_name = r#"Todo "Pro""#.into();
    for plugin in PluginTemplate::ALL {
        let files = setup.plugin_files(plugin);
        let paths: Vec<_> = files.iter().map(|(path, _)| path.clone()).collect();
        assert_eq!(
            paths,
            [
                PathBuf::from(plugin.folder()).join("Cargo.toml"),
                PathBuf::from(plugin.folder()).join("src/lib.rs"),
            ]
        );
        for (_, text) in &files {
            assert!(!text.contains("{{"), "{text}");
        }
        let (_, manifest) = &files[0];
        assert!(manifest.contains(&format!("name = \"todo-app-{}\"", plugin.folder())));
        assert!(manifest.contains("git = \"https://github.com/losos-project/derisk\""));
        let (_, source) = &files[1];
        assert!(source.contains(r#"Manifest::new("todo-app","#));
        assert!(source.contains(r#"Todo \"Pro\""#));
    }
    let prompt = setup.prompt();
    assert!(prompt.contains("wasm-tools component new"));
    assert!(prompt.contains("todo_app_palette_plugin.wasm"));
    assert!(prompt.contains("~/.local/share/derisk/widget-plugins/"));
    assert!(
        setup
            .instructions()
            .contains("a derisk overview widget plugin in widget-plugin/")
    );
}

#[test]
fn writing_files_keeps_what_is_there() -> miette::Result<()> {
    let folder = std::env::temp_dir().join(format!("derisk-agent-setup-{}", std::process::id()));
    let mut setup = todo();
    setup.metadata.folder = folder.display().to_string();
    setup.widget_plugin = true;
    let lib = folder.join("widget-plugin/src/lib.rs");
    std::fs::create_dir_all(lib.parent().ok_or_else(|| miette::miette!("no parent"))?)
        .into_diagnostic()?;
    std::fs::write(&lib, "// mine").into_diagnostic()?;
    setup.write_files().into_diagnostic()?;
    assert_eq!(std::fs::read_to_string(&lib).into_diagnostic()?, "// mine");
    assert!(folder.join("widget-plugin/Cargo.toml").is_file());
    std::fs::remove_dir_all(&folder).into_diagnostic()?;
    Ok(())
}
