//! Asking systemd-resolved, over Varlink, which phones the network has.

use std::{
    io::{self, BufRead, BufReader, Write},
    os::unix::net::UnixStream,
    time::Duration,
};

use serde_json::{Value, json};

use super::found::{Instance, Seen, Service};

/// A connection to resolved.
pub struct Resolved {
    stream: BufReader<UnixStream>,
}

impl Resolved {
    /// Connects to this computer's.
    ///
    /// # Errors
    /// When it does not run.
    pub fn connect() -> io::Result<Self> {
        let stream = UnixStream::connect("/run/systemd/resolve/io.systemd.Resolve")?;
        Ok(Self {
            stream: BufReader::new(stream),
        })
    }

    /// What ends a connection from another thread.
    ///
    /// # Errors
    /// When there are too many files open.
    pub fn handle(&self) -> io::Result<UnixStream> {
        self.stream.get_ref().try_clone()
    }

    /// Tells `tell` which phones come and go, until resolved stops.
    ///
    /// # Errors
    /// Always: when it stops, or why it did not start.
    pub fn browse(mut self, tell: &mut dyn FnMut(Seen)) -> io::Error {
        let asked = json!({ "type": "_kdeconnect._udp", "domain": "local" });
        if let Err(error) = self.send("io.systemd.Resolve.BrowseServices", &asked, true) {
            return error;
        }
        loop {
            match self.receive() {
                Ok(reply) => Seen::read(&reply).for_each(&mut *tell),
                Err(error) => return error,
            }
        }
    }

    /// Where `instance` is and what it says of itself.
    ///
    /// # Errors
    /// When resolved does not find out.
    pub fn resolve(instance: &Instance) -> io::Result<Service> {
        let mut resolved = Self::connect()?;
        let patience = Duration::from_secs(20);
        resolved.stream.get_ref().set_read_timeout(Some(patience))?;
        let asked = instance.question();
        resolved.send("io.systemd.Resolve.ResolveService", &asked, false)?;
        Service::read(&resolved.receive()?).ok_or_else(|| io::ErrorKind::InvalidData.into())
    }

    /// A call is one JSON object and a NUL.
    fn send(&mut self, method: &str, parameters: &Value, more: bool) -> io::Result<()> {
        let call = json!({ "method": method, "parameters": parameters, "more": more });
        let mut call = serde_json::to_vec(&call)?;
        call.push(0);
        self.stream.get_mut().write_all(&call)
    }

    fn receive(&mut self) -> io::Result<Value> {
        let mut message = Vec::new();
        self.stream.read_until(0, &mut message)?;
        if message.pop() != Some(0) {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        let mut reply: Value = serde_json::from_slice(&message)?;
        match reply.get("error").and_then(Value::as_str) {
            Some(error) => Err(io::Error::other(error.to_owned())),
            None => Ok(reply["parameters"].take()),
        }
    }
}
