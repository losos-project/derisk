//! The session's units, and derisk's place among them.

mod activation;
mod launching;
mod logind;

use std::{os::unix::net::UnixDatagram, process::Command, time::Duration};

use derisk::systemd::{self, FocusBoost, FullscreenTarget};

#[test]
fn session_start_exports_environment_then_starts_the_target() {
    let cmds: Vec<_> = systemd::session_start_argv("wayland-7").collect();
    assert_eq!(cmds[0][..3], ["systemctl", "--user", "set-environment"]);
    assert!(cmds[0].contains(&"WAYLAND_DISPLAY=wayland-7".to_owned()));
    assert!(cmds[0].contains(&"XDG_SESSION_TYPE=wayland".to_owned()));
    assert!(cmds[0].contains(&"DISPLAY=".to_owned()));
    assert_eq!(cmds[1][0], "dbus-update-activation-environment");
    assert!(cmds[1].contains(&"WAYLAND_DISPLAY=wayland-7".to_owned()));
    assert!(cmds[1].contains(&"DISPLAY=".to_owned()));
    assert_eq!(
        cmds.last().unwrap().last().unwrap(),
        "derisk-session.target"
    );
}

#[test]
fn a_fullscreen_window_starts_a_target_and_no_frame_waits_for_it() {
    let words = |on| FullscreenTarget::argv(on).join(" ");
    let start = "systemctl --user --no-block start derisk-fullscreen.target";
    assert_eq!(words(true), start);
    assert_eq!(words(false), start.replace("start", "stop"));
    let units = concat!(env!("CARGO_MANIFEST_DIR"), "/data/systemd/user");
    let unit = std::path::Path::new(units).join("derisk-fullscreen.target");
    assert!(unit.is_file(), "{unit:?}");
}

#[test]
fn units_are_found_from_cgroups_and_failed_lists() {
    let cg = "0::/user.slice/user-1000.slice/user@1000.service/app.slice/app-graphical.slice/app-derisk-foot@1.service\n";
    assert_eq!(
        systemd::unit_from_cgroup(cg).as_deref(),
        Some("app-derisk-foot@1.service")
    );
    assert_eq!(systemd::unit_from_cgroup("12:cpu:/x\n"), None);
    let out = "foo.service loaded failed failed Foo\nbar.socket loaded failed failed Bar\n";
    assert_eq!(
        systemd::parse_failed_units(out).collect::<Vec<_>>(),
        ["foo.service", "bar.socket"]
    );
}

#[test]
fn focus_boost_moves_weight_between_app_units_only() {
    let mut boost = FocusBoost::default();
    let first: Vec<_> = boost.focus(Some("app-a.service")).collect();
    assert_eq!(first.len(), 1);
    assert!(first[0].contains(&"CPUWeight=400".to_owned()));
    assert_eq!(boost.focus(Some("app-a.service")).count(), 0);
    let second: Vec<_> = boost.focus(Some("app-b.service")).collect();
    assert_eq!(second.len(), 2);
    assert!(second[0].contains(&"app-a.service".to_owned()));
    assert!(second[0].contains(&"CPUWeight=100".to_owned()));
    // Never boosts system or session units.
    let third: Vec<_> = boost.focus(Some("dbus.service")).collect();
    assert_eq!(third.len(), 1);
    assert!(third[0].contains(&"app-b.service".to_owned()));
}

#[test]
fn socket_activation_and_watchdog_check_the_pid() {
    assert_eq!(systemd::listen_fd_from(Some("42"), Some("1"), 42), Some(3));
    assert_eq!(systemd::listen_fd_from(Some("41"), Some("1"), 42), None);
    assert_eq!(systemd::listen_fd_from(Some("42"), Some("0"), 42), None);
    assert_eq!(
        systemd::watchdog_interval_from(Some("30000000"), Some("42"), 42),
        Some(Duration::from_secs(15))
    );
    assert_eq!(
        systemd::watchdog_interval_from(Some("30000000"), Some("1"), 42),
        None
    );
    assert_eq!(systemd::watchdog_interval_from(None, None, 42), None);
}

#[test]
fn agent_reports_readiness_over_notify_socket() {
    let dir = std::env::temp_dir().join(format!("derisk-notify-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("notify");
    let _ = std::fs::remove_file(&path);
    let socket = UnixDatagram::bind(&path).unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    let status = Command::new(env!("CARGO_BIN_EXE_derisk"))
        .arg("agent")
        .env("NOTIFY_SOCKET", &path)
        .stdin(std::process::Stdio::null())
        .status()
        .unwrap();
    assert!(status.success());
    let mut buf = [0; 256];
    let n = socket.recv(&mut buf).unwrap();
    assert!(
        std::str::from_utf8(&buf[..n])
            .unwrap()
            .starts_with("READY=1\nSTATUS=")
    );
    let n = socket.recv(&mut buf).unwrap();
    assert_eq!(&buf[..n], b"STOPPING=1");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn shipped_units_wire_socket_activation() {
    let root = env!("CARGO_MANIFEST_DIR");
    let socket =
        std::fs::read_to_string(format!("{root}/data/systemd/user/derisk-agent.socket")).unwrap();
    let service =
        std::fs::read_to_string(format!("{root}/data/systemd/user/derisk-agent.service")).unwrap();
    assert!(socket.contains("SocketMode=0600"));
    assert!(service.contains("Type=notify"));
    assert!(service.contains("--socket-activated"));
    assert!(service.contains("WatchdogSec="));
}
