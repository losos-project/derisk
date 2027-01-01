//! One run of flatpak or another program, read while it runs and ended when it is
//! called off.

use derisk_words::t;
use std::{
    ffi::OsStr,
    io::Read,
    process::{Child, Command, ExitStatus, Stdio},
    sync::mpsc::{Receiver, RecvTimeoutError, channel},
    time::{Duration, Instant},
};

use rustix::process::{Pid, Signal, kill_process};

use super::{Stop, failure};
use crate::stores::Ended;

/// How often a run that says nothing is looked at.
const LOOK: Duration = Duration::from_millis(50);

/// How long what it printed last may take to come once it has ended.
/// Something it started may keep the pipe open for longer.
const REST: Duration = Duration::from_secs(1);

/// How long flatpak may take to end when it is asked to.
const GRACE: Duration = Duration::from_secs(5);

pub(crate) struct Program {
    child: Child,
    output: Receiver<Vec<u8>>,
    errors: Receiver<Vec<u8>>,
}

impl Program {
    pub(crate) fn start(program: &OsStr, args: &[&str]) -> Result<Self, String> {
        let mut child = Command::new(program)
            .args(args)
            // Its own words, which the store looks for some of, and which
            // would otherwise be the only ones in another language.
            .env("LANGUAGE", "C")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| {
                t!(
                    "Could not run %{program}: %{error}",
                    program = program.to_string_lossy(),
                    error = e
                )
            })?;
        Ok(Self {
            output: Self::read(child.stdout.take()),
            errors: Self::read(child.stderr.take()),
            child,
        })
    }

    /// Reads `pipe` on a thread of its own, so a full pipe on either side
    /// never stops flatpak, and waiting for one never keeps it from being
    /// ended. The thread ends with the pipe.
    pub(crate) fn read(pipe: Option<impl Read + Send + 'static>) -> Receiver<Vec<u8>> {
        let (send, chunks) = channel();
        std::thread::spawn(move || {
            let mut pipe = pipe?;
            let mut chunk = [0; 4096];
            while let Ok(read) = pipe.read(&mut chunk) {
                if read == 0 {
                    break;
                }
                send.send(chunk[..read].to_vec()).ok()?;
            }
            Some(())
        });
        chunks
    }

    /// Hands each line to `line` until flatpak ends, or ends it once `stop`
    /// is asked. Returns what it printed, or its failure in its own words.
    pub(crate) fn finish(
        mut self,
        stop: &Stop,
        line: &mut dyn FnMut(&str),
    ) -> Result<String, Ended> {
        let mut lines = Lines::default();
        let status = loop {
            match self.output.recv_timeout(LOOK) {
                Ok(chunk) => lines.take(&chunk, line),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => std::thread::sleep(LOOK / 10),
            }
            if let Some(status) = self
                .child
                .try_wait()
                .map_err(|e| Ended::from(e.to_string()))?
            {
                break status;
            }
            if stop.asked() {
                self.end();
                return Err(Ended::from(t!("Cancelled").to_owned()));
            }
        };
        while let Ok(chunk) = self.output.recv_timeout(REST) {
            lines.take(&chunk, line);
        }
        self.told(status, &lines)
    }

    fn told(&self, status: ExitStatus, lines: &Lines) -> Result<String, Ended> {
        let output = String::from_utf8_lossy(&lines.all).into_owned();
        if status.success() {
            return Ok(output);
        }
        let mut errors = Vec::new();
        while let Ok(chunk) = self.errors.recv_timeout(REST) {
            errors.extend(chunk);
        }
        Err(Ended {
            code: status.code(),
            why: failure(&String::from_utf8_lossy(&errors), &output),
        })
    }

    /// Asks flatpak to end, which it does at once, tidying its terminal;
    /// one that does not is killed. It is this one's own child and not
    /// waited for yet, so no other process can have its number.
    fn end(&mut self) {
        let asked = Instant::now();
        let _ = kill_process(Pid::from_child(&self.child), Signal::TERM);
        while asked.elapsed() < GRACE {
            if !matches!(self.child.try_wait(), Ok(None)) {
                return;
            }
            std::thread::sleep(LOOK / 5);
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// What flatpak printed, in lines. It draws its progress over itself with
/// carriage returns on some terminals, so either ends a line.
#[derive(Default)]
struct Lines {
    all: Vec<u8>,
    pending: Vec<u8>,
}

impl Lines {
    fn take(&mut self, chunk: &[u8], line: &mut dyn FnMut(&str)) {
        self.all.extend(chunk);
        for &byte in chunk {
            if byte != b'\r' && byte != b'\n' {
                self.pending.push(byte);
                continue;
            }
            let text = String::from_utf8_lossy(&self.pending);
            if !text.trim().is_empty() {
                line(text.trim_end());
            }
            self.pending.clear();
        }
    }
}
