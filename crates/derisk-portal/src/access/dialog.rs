//! derisk's own dialog and picker windows: finding the program, running it for
//! a request, and taking it down when the app gives up.

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::Mutex,
};

use derisk_words::t;

use super::Question;

/// derisk's dialog program: `$DERISK_PORTAL_DIALOG`, else `derisk-gpui`
/// beside this binary or on `PATH`. `None` when there is none, and then the
/// GTK backend asks.
#[must_use]
pub fn dialog_program() -> Option<PathBuf> {
    if let Some(program) = std::env::var_os("DERISK_PORTAL_DIALOG") {
        return Some(PathBuf::from(program));
    }
    let beside = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join("derisk-gpui")));
    let on_path = std::env::var_os("PATH")
        .into_iter()
        .flat_map(|path| std::env::split_paths(&path).collect::<Vec<_>>())
        .map(|dir| dir.join("derisk-gpui"));
    beside.into_iter().chain(on_path).find(|p| is_executable(p))
}

fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.metadata()
        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

/// The `derisk-gpui ask` arguments for `q`.
pub fn dialog_args<'a>(
    q: &Question<'a>,
    deny_label: &'a str,
) -> impl Iterator<Item = String> + use<'a> {
    let flags = [
        ("--title", q.title),
        ("--subtitle", q.subtitle),
        ("--body", q.body),
        ("--grant", q.grant_label),
        ("--deny", deny_label),
        ("--app", q.app),
        ("--parent", q.parent_window),
    ];
    std::iter::once("ask".to_owned()).chain(
        flags
            .into_iter()
            .filter(|(_, value)| !value.is_empty())
            .flat_map(|(flag, value)| [flag.to_owned(), value.to_owned()]),
    )
}

/// Dialogs `derisk-gpui ask` is showing, by request token, so `close` can
/// end one.
pub(super) static SHOWING: Mutex<Option<HashMap<String, tokio::sync::oneshot::Sender<()>>>> =
    Mutex::new(None);

pub(super) async fn ask_derisk(
    program: &Path,
    token: &str,
    q: &Question<'_>,
) -> std::io::Result<bool> {
    let mut command = tokio::process::Command::new(program);
    command.args(dialog_args(q, t!("Cancel")));
    Ok(run_closable(token, command, "")
        .await?
        .is_some_and(|(granted, _)| granted))
}

/// Runs one of derisk's own windows for the request `token`, given `input`: whether it
/// succeeded and what it printed, or `None` when the app gave up first ([`super::close`]).
///
/// # Errors
/// When the window cannot be started, or what it prints is not UTF-8.
pub async fn run_closable(
    token: &str,
    mut command: tokio::process::Command,
    input: &str,
) -> std::io::Result<Option<(bool, String)>> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let mut child = command
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .kill_on_drop(true)
        .spawn()?;
    let (stdin, mut stdout) = (child.stdin.take(), child.stdout.take());
    let (closed, close) = tokio::sync::oneshot::channel();
    SHOWING
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get_or_insert_default()
        .insert(token.to_owned(), closed);
    let finished = tokio::select! {
        done = async {
            if let Some(mut window) = stdin.filter(|_| !input.is_empty()) {
                window.write_all(input.as_bytes()).await?;
            }
            let mut text = String::new();
            if let Some(out) = stdout.as_mut() {
                out.read_to_string(&mut text).await?;
            }
            Ok::<_, std::io::Error>((child.wait().await?.success(), text))
        } => Some(done),
        // The app gave up on its request: the window goes down unanswered,
        // killed when `child` is dropped.
        _ = close => None,
    };
    if let Some(showing) = SHOWING
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .as_mut()
    {
        showing.remove(token);
    }
    finished.transpose()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dialog_args_leave_out_empty_values() {
        let q = Question {
            app_id: "org.example.App",
            app: "Example",
            parent_window: "",
            title: "Take a screenshot?",
            subtitle: "Example wants a picture of the whole screen.",
            body: "",
            grant_label: "Take Screenshot",
        };
        assert_eq!(
            dialog_args(&q, "Cancel").collect::<Vec<_>>(),
            [
                "ask",
                "--title",
                "Take a screenshot?",
                "--subtitle",
                "Example wants a picture of the whole screen.",
                "--grant",
                "Take Screenshot",
                "--deny",
                "Cancel",
                "--app",
                "Example",
            ]
        );
    }
}
