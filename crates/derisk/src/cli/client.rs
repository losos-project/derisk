//! The commands that talk to the running session over its agent socket.

use std::{
    io::{self, BufRead, BufReader, Write},
    os::unix::net::UnixStream,
    path::PathBuf,
};

use derisk_desktop::packed::Packed;
use derisk_ipc::ipc;

use super::{Result, usage::usage};

/// The running session's agent socket: `$DERISK_AGENT_SOCKET`, else
/// `$XDG_RUNTIME_DIR/derisk/agent.sock`.
fn session_socket() -> Result<PathBuf> {
    if let Some(path) = std::env::var_os("DERISK_AGENT_SOCKET") {
        return Ok(path.into());
    }
    let dir = std::env::var_os("XDG_RUNTIME_DIR").ok_or("XDG_RUNTIME_DIR is not set")?;
    Ok(PathBuf::from(dir).join("derisk").join("agent.sock"))
}

/// `derisk launch <app> [--action <id> | <file>...]`, the `Exec` of
/// derisk's own `.desktop` files. Files are made absolute here, since the
/// session resolves paths from its own directory, not the caller's: the
/// Text Editor takes `xdg-open notes.txt` from a terminal this way.
pub fn launch(args: &[String]) -> Result {
    let actions = match args {
        [app] => vec![serde_json::json!({"action": "launch", "app": app})],
        [app, flag, id] if flag == "--action" => {
            vec![serde_json::json!({"action": "launch_action", "app": app, "id": id})]
        }
        [app, files @ ..] if !app.starts_with('-') && files.iter().all(|f| f != "--action") => {
            let cwd = std::env::current_dir()?;
            files
                .iter()
                .map(|file| {
                    // A link (`webcal://…`) is no file to look for here.
                    let path = if file.contains("://") {
                        PathBuf::from(file)
                    } else {
                        cwd.join(file)
                    };
                    serde_json::json!({"action": "open_in", "app": app, "path": path})
                })
                .collect()
        }
        _ => {
            return Err(usage(
                "usage: derisk launch <APP> [--action <ID> | <FILE>...]",
            ));
        }
    };
    send(&serde_json::json!({"method": "dispatch", "actions": actions}).to_string())
}

/// `derisk choose`: the lines on stdin as a choice on screen, the one
/// picked printed as it came. xdg-desktop-portal-wlr runs it as its
/// `dmenu` chooser to ask which screen or window to share.
pub fn choose(args: &[String]) -> Result {
    let title = match args {
        [] => None,
        [flag, title] if flag == "--title" => Some(title.clone()),
        _ => return Err(usage("usage: derisk choose [--title <TEXT>]")),
    };
    let options: Vec<String> = io::stdin()
        .lock()
        .lines()
        .map_while(std::result::Result::ok)
        .filter(|line| !line.trim().is_empty())
        .collect();
    let request = serde_json::json!({"method": "choose", "title": title, "options": options});
    let path = session_socket()?;
    let mut stream = UnixStream::connect(&path)
        .map_err(|e| format!("no derisk session on {}: {e}", path.display()))?;
    writeln!(stream, "{request}")?;
    let mut response = String::new();
    BufReader::new(stream).read_line(&mut response)?;
    let value: serde_json::Value = serde_json::from_str(&response)?;
    match value["result"].as_str() {
        Some(picked) if value["ok"] == true => {
            println!("{picked}");
            Ok(())
        }
        _ => Err(value["error"]
            .as_str()
            .unwrap_or("no answer")
            .to_owned()
            .into()),
    }
}

/// Sends one request line to the running session and prints the response.
pub fn send(line: &str) -> Result {
    let line = line.trim();
    if line.is_empty() {
        return Err("send needs a JSON request".into());
    }
    let path = session_socket()?;
    let mut stream = UnixStream::connect(&path)
        .map_err(|e| format!("no derisk session on {}: {e}", path.display()))?;
    writeln!(stream, "{line}")?;
    let mut response = String::new();
    BufReader::new(stream).read_line(&mut response)?;
    let value: serde_json::Value = serde_json::from_str(&response)?;
    println!("{}", serde_json::to_string_pretty(&value)?);
    if value["ok"] == false {
        std::process::exit(1);
    }
    Ok(())
}

/// `derisk mcp`: an MCP server on stdio whose tool calls go to the running
/// session, one connection each, like `derisk send`.
pub fn mcp() -> Result {
    let mut session =
        |request: &serde_json::Value| -> std::result::Result<serde_json::Value, String> {
            let path = session_socket().map_err(|e| e.to_string())?;
            let mut stream = UnixStream::connect(&path)
                .map_err(|e| format!("no derisk session on {}: {e}", path.display()))?;
            writeln!(stream, "{request}").map_err(|e| e.to_string())?;
            let mut response = String::new();
            BufReader::new(stream)
                .read_line(&mut response)
                .map_err(|e| e.to_string())?;
            serde_json::from_str(&response).map_err(|e| format!("bad answer from the session: {e}"))
        };
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout().lock();
    let mut input = stdin.lock();
    while let Some(line) = ipc::read_request(&mut input)? {
        if line.trim().is_empty() {
            continue;
        }
        if let Some(reply) = derisk_ipc::mcp::respond(&line, &mut session) {
            writeln!(stdout, "{reply}")?;
            stdout.flush()?;
        }
    }
    Ok(())
}

/// Opens one of derisk's apps from its Flatpak. The session runs this.
pub fn app(args: &[String]) -> Result {
    let status = Packed::open(args)?;
    if status.success() {
        return Ok(());
    }
    Err(format!("the app ended with {status}").into())
}
