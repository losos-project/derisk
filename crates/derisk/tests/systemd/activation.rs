//! The agent on a socket that systemd passes as descriptor 3.

use std::{
    fs,
    io::{BufRead, BufReader, Write},
    os::{
        fd::OwnedFd,
        unix::net::{UnixListener, UnixStream},
    },
    path::PathBuf,
    process::{Child, Command, Stdio},
};

/// A socket and the agent started on it, as `derisk-agent.socket` does.
struct Activated {
    path: PathBuf,
    agent: Child,
}

impl Activated {
    /// Starts the agent with the socket as descriptor 3. `variables` is
    /// shell, where `$$` is the PID the agent will have.
    fn start(name: &str, variables: &str) -> Self {
        let path = std::env::temp_dir().join(format!("derisk-{name}-{}", std::process::id()));
        let _ = fs::remove_file(&path);
        let listener = UnixListener::bind(&path).unwrap();
        let agent = Command::new("/bin/sh")
            .arg("-c")
            .arg(format!(
                "exec env -u LISTEN_PID -u LISTEN_FDS {variables} \"$0\" agent --socket-activated 3<&0 0</dev/null"
            ))
            .arg(env!("CARGO_BIN_EXE_derisk"))
            .stdin(OwnedFd::from(listener))
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        Self { path, agent }
    }
}

impl Drop for Activated {
    fn drop(&mut self) {
        let _ = self.agent.kill();
        let _ = self.agent.wait();
        let _ = fs::remove_file(&self.path);
    }
}

#[test]
fn the_agent_answers_on_the_socket_systemd_passed() {
    let activated = Activated::start("activated", "LISTEN_PID=$$ LISTEN_FDS=1");
    let mut stream = UnixStream::connect(&activated.path).unwrap();
    stream.write_all(b"{\"method\":\"state\"}\n").unwrap();
    let mut answer = String::new();
    BufReader::new(&stream).read_line(&mut answer).unwrap();
    assert!(answer.contains("\"ok\":true"), "{answer}");

    // What the agent spawns must not inherit the socket (O_CLOEXEC).
    let info = fs::read_to_string(format!("/proc/{}/fdinfo/3", activated.agent.id())).unwrap();
    let flags = info.lines().find_map(|l| l.strip_prefix("flags:")).unwrap();
    let flags = u32::from_str_radix(flags.trim(), 8).unwrap();
    assert_ne!(flags & 0o2_000_000, 0, "{info}");
}

#[test]
fn a_socket_meant_for_no_one_is_refused() {
    let mut activated = Activated::start("unnamed", "LISTEN_FDS=1");
    assert!(!activated.agent.wait().unwrap().success());
    let mut said = String::new();
    let stderr = activated.agent.stderr.take().unwrap();
    BufReader::new(stderr).read_line(&mut said).unwrap();
    assert!(said.contains("no socket passed by systemd"), "{said}");
}
