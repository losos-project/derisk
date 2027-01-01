//! Asking the service.

use std::{
    env,
    io::{self, BufRead, BufReader, Read, Write},
    os::unix::net::UnixStream,
    path::{Path, PathBuf},
    time::Duration,
};

use crate::{Answer, Ask};

/// Where the service listens.
pub struct Socket;

impl Socket {
    /// `derisk/connect.sock` under `$XDG_RUNTIME_DIR`.
    #[must_use]
    pub fn path() -> Option<PathBuf> {
        let runtime = env::var_os("XDG_RUNTIME_DIR").filter(|dir| !dir.is_empty())?;
        Some(PathBuf::from(runtime).join("derisk/connect.sock"))
    }
}

/// A connection to the service.
#[derive(Debug)]
pub struct Client {
    stream: BufReader<UnixStream>,
}

impl Client {
    /// Connects to the service at `socket`.
    ///
    /// # Errors
    /// When the service does not run.
    pub fn connect(socket: &Path) -> io::Result<Self> {
        let stream = UnixStream::connect(socket)?;
        stream.set_read_timeout(Some(Duration::from_secs(5)))?;
        stream.set_write_timeout(Some(Duration::from_secs(5)))?;
        Ok(Self {
            stream: BufReader::new(stream),
        })
    }

    /// Asks `ask`, and gives the answer.
    ///
    /// # Errors
    /// When the service stops or does not answer.
    pub fn ask(&mut self, ask: &Ask) -> io::Result<Answer> {
        let mut line = serde_json::to_vec(ask)?;
        line.push(b'\n');
        self.stream.get_mut().write_all(&line)?;
        let mut answer = String::new();
        let most = 1 << 20;
        if self.stream.by_ref().take(most).read_line(&mut answer)? == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        Ok(serde_json::from_str(&answer)?)
    }
}

#[cfg(test)]
mod tests;
