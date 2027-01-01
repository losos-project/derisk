//! The socket that Settings asks the service over.

use std::{
    fs,
    io::{self, BufRead, BufReader, Read, Write},
    os::unix::{fs::DirBuilderExt, net::UnixListener, net::UnixStream},
    path::Path,
    sync::Arc,
    thread,
};

use super::desk::Desk;

/// The service's end of the socket.
pub struct Control {
    listener: UnixListener,
}

impl Control {
    /// Listens at `socket`, where only this person can connect: the folder
    /// it is in is theirs alone.
    ///
    /// # Errors
    /// When it cannot be made.
    pub fn at(socket: &Path) -> io::Result<Self> {
        if let Some(folder) = socket.parent() {
            let mut builder = fs::DirBuilder::new();
            builder.recursive(true).mode(0o700).create(folder)?;
        }
        // One left by a service that was killed is in the way.
        let _ = fs::remove_file(socket);
        let listener = UnixListener::bind(socket)?;
        Ok(Self { listener })
    }

    /// Answers whoever connects, for good.
    pub fn serve(&self, desk: &Arc<Desk>) {
        for stream in self.listener.incoming().flatten() {
            let desk = desk.clone();
            thread::spawn(move || {
                if let Err(error) = Self::answer(stream, &desk) {
                    tracing::debug!(%error, "stopped answering");
                }
            });
        }
    }

    fn answer(stream: UnixStream, desk: &Arc<Desk>) -> io::Result<()> {
        let mut stream = BufReader::new(stream);
        loop {
            let mut line = String::new();
            if stream.by_ref().take(1 << 16).read_line(&mut line)? == 0 {
                return Ok(());
            }
            let answer = desk.answer(serde_json::from_str(&line)?)?;
            let mut answer = serde_json::to_vec(&answer)?;
            answer.push(b'\n');
            stream.get_mut().write_all(&answer)?;
        }
    }
}
