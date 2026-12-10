//! Starts the real compositor on the headless backend with the real shell
//! and foot, and checks over the IPC socket that the shell surface and the
//! client window are mapped, that closing works, and that a screenshot shows
//! both. Needs foot on PATH and a WebKitGTK that can start (the Nix check
//! provides both); set SMITHAY_TAURI_SKIP_SMOKE=1 to skip elsewhere.

use std::{
    path::{Path, PathBuf},
    process::{Child, Command as Process, Stdio},
    time::{Duration, Instant},
};

use serde_json::Value;
use smithay_tauri::{ipc::Command, ipc_client::IpcClient};

const SIZE: (u32, u32) = (1280, 800);
const RESERVE_LEFT: i64 = 280;

struct Compositor(Child);

impl Drop for Compositor {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn call(socket: &Path, command: Command) -> Option<Value> {
    IpcClient::connect(socket).ok()?.call(command).ok()
}

fn wait_for(what: &str, timeout: Duration, mut check: impl FnMut() -> bool) {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if check() {
            return;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    panic!("timed out after {timeout:?} waiting for {what}");
}

fn pixel(png_path: &Path, x: u32, y: u32) -> [u8; 3] {
    let decoder = png::Decoder::new(std::io::BufReader::new(
        std::fs::File::open(png_path).expect("open png"),
    ));
    let mut reader = decoder.read_info().expect("png header");
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).expect("png frame");
    assert_eq!((info.width, info.height), SIZE);
    let i = ((y * info.width + x) * 4) as usize;
    [buf[i], buf[i + 1], buf[i + 2]]
}

#[test]
fn shell_and_foot_are_mapped_managed_and_drawn() {
    if std::env::var_os("SMITHAY_TAURI_SKIP_SMOKE").is_some() {
        eprintln!("SMITHAY_TAURI_SKIP_SMOKE is set; skipping");
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    let socket = dir.path().join("ipc.sock");
    let log = std::fs::File::create(dir.path().join("compositor.log")).expect("log file");

    let child = Process::new(env!("CARGO_BIN_EXE_smithay-tauri"))
        .args(["--backend", "headless", "--size", "1280x800", "--ipc"])
        .arg(&socket)
        .args(["--spawn", "foot --app-id smoke-foot"])
        .env("XDG_RUNTIME_DIR", dir.path())
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .stdout(Stdio::null())
        .stderr(log)
        .spawn()
        .expect("start smithay-tauri");
    let _compositor = Compositor(child);
    let dump_log =
        || std::fs::read_to_string(dir.path().join("compositor.log")).unwrap_or_default();

    let mut status = Value::Null;
    let ready = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        wait_for(
            "the shell surface and one window",
            Duration::from_secs(120),
            || {
                status = call(&socket, Command::Status).unwrap_or(Value::Null);
                status["shell_mapped"] == true && status["windows"].as_u64() == Some(1)
            },
        )
    }));
    if ready.is_err() {
        panic!(
            "not ready, last status {status}; compositor log:\n{}",
            dump_log()
        );
    }

    let windows = call(&socket, Command::Windows).expect("windows");
    let foot = &windows[0];
    assert_eq!(foot["app_id"], "smoke-foot", "{windows}");
    assert_eq!(foot["focused"], true, "{windows}");
    assert!(
        foot["x"].as_i64().unwrap_or(0) >= RESERVE_LEFT,
        "foot is tiled beside the shell strip: {foot}"
    );
    let id = foot["id"].as_u64().expect("window id");

    let shots = std::env::var_os("SMITHAY_TAURI_SHOTS")
        .map_or_else(|| dir.path().to_owned(), PathBuf::from);
    std::fs::create_dir_all(&shots).expect("shots dir");
    let shot = shots.join("smoke-shell-and-foot.png");
    // Give the webview a moment to paint past its first frame.
    std::thread::sleep(Duration::from_secs(2));
    let size = call(&socket, Command::Screenshot { path: shot.clone() }).expect("screenshot");
    assert_eq!(
        size,
        serde_json::json!({ "width": SIZE.0, "height": SIZE.1 })
    );
    let clear = [20, 20, 25];
    let sidebar = pixel(&shot, 140, 600);
    let terminal = pixel(&shot, 800, 400);
    assert_ne!(sidebar, clear, "the shell drew its sidebar");
    assert_ne!(terminal, clear, "foot drew its window");
    assert_ne!(
        sidebar, terminal,
        "the strip and the window are different surfaces"
    );

    let mut events = IpcClient::subscribe(&socket).expect("subscribe");
    call(&socket, Command::Close { window: id }).expect("close");
    let closed = events
        .find_map(|e| {
            let e = e.ok()?;
            (e["event"] == "window_closed").then_some(e)
        })
        .expect("a window_closed event");
    assert_eq!(closed["id"].as_u64(), Some(id));
    wait_for("the window list to empty", Duration::from_secs(10), || {
        call(&socket, Command::Windows).is_some_and(|w| w.as_array().is_some_and(Vec::is_empty))
    });

    call(&socket, Command::Quit).expect("quit");
}
