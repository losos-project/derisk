//! Starting an app from the Agent's template, and building and running one.

use std::{
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use derisk_agent_preview::PreviewSource;
use miette::{Context as _, IntoDiagnostic as _, Result, bail};
use serde_json::{Value, json};

use super::{OUTPUT_LINES, ToolContext, control, tail};
use crate::store::ArtifactKind;

pub(super) fn preview_build(
    context: &ToolContext,
    dir: &Path,
    package: Option<&str>,
    title: Option<&str>,
) -> Result<String> {
    let mut command = Command::new("cargo");
    command
        .args([
            "build",
            "--release",
            "--message-format=json-render-diagnostics",
        ])
        .current_dir(dir)
        .stdin(Stdio::null());
    if let Some(package) = package {
        command.args(["--package", package]);
    }
    let output = command
        .output()
        .into_diagnostic()
        .context("cargo is not on PATH")?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !output.status.success() {
        bail!("cargo build failed:\n{}", tail(&stderr, OUTPUT_LINES));
    }
    let (package_name, executable) = String::from_utf8_lossy(&output.stdout)
        .lines()
        .rev()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|message| message["reason"] == "compiler-artifact")
        .filter_map(|message| {
            let executable = message["executable"].as_str()?.to_owned();
            let package = message["target"]["name"].as_str()?.to_owned();
            Some((package, executable))
        })
        .next()
        .context("cargo built no binary; a preview app needs a [[bin]] or src/main.rs")?;
    let source = PreviewSource::Native {
        program: PathBuf::from(&executable),
        args: Vec::new(),
        cwd: Some(dir.to_path_buf()),
    };
    context.store.add_artifact(
        &context.project_id,
        context.chat_id.as_deref(),
        title.unwrap_or(&package_name),
        ArtifactKind::App {
            source: source.clone(),
        },
    )?;
    let shown = match control(&json!({"method": "preview_run", "source": source})) {
        Ok(_) => {
            "It was started from the Agent's preview tab; call preview_status to check it is running."
        }
        Err(_) => "The Agent's window is not open, so it was only saved as an artifact.",
    };
    Ok(format!("Built {executable}. {shown}"))
}

pub(super) fn scaffold(dir: &Path, name: &str) -> Result<String> {
    // An empty folder is fine: the setup wizard creates the app's folder
    // before the agent scaffolds into it.
    if dir.exists() && std::fs::read_dir(dir).into_diagnostic()?.next().is_some() {
        bail!("{} already exists and is not empty", dir.display());
    }
    if name.is_empty()
        || !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        bail!("`{name}` is not a valid cargo package name");
    }
    std::fs::create_dir_all(dir.join("src")).into_diagnostic()?;
    std::fs::write(
        dir.join("Cargo.toml"),
        include_str!("../../templates/app/Cargo.toml").replace("APP_NAME", name),
    )
    .into_diagnostic()?;
    std::fs::write(
        dir.join("src/main.rs"),
        include_str!("../../templates/app/main.rs").replace("APP_NAME", name),
    )
    .into_diagnostic()?;
    std::fs::write(dir.join(".gitignore"), "/target\n").into_diagnostic()?;
    Ok(format!(
        "Created {name} in {}. Edit src/main.rs, then call preview_build with dir {}.",
        dir.display(),
        dir.display()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaffold_refuses_folders_with_files_and_bad_names() -> Result<()> {
        let dir = tempfile::tempdir().into_diagnostic()?;
        std::fs::write(dir.path().join("notes.txt"), "").into_diagnostic()?;
        assert!(scaffold(dir.path(), "app").is_err());
        std::fs::create_dir(dir.path().join("empty")).into_diagnostic()?;
        scaffold(&dir.path().join("empty"), "empty")?;
        assert!(scaffold(&dir.path().join("x"), "bad name").is_err());
        scaffold(&dir.path().join("app"), "app")?;
        let manifest =
            std::fs::read_to_string(dir.path().join("app/Cargo.toml")).into_diagnostic()?;
        assert!(manifest.contains("name = \"app\""));
        assert!(!manifest.contains("APP_NAME"));
        Ok(())
    }
}
