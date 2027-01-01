//! The receiving half of a link.

use std::{
    io::{self, Read},
    sync::{Arc, PoisonError},
};

use super::{Link, Packet};

/// Receives a link's packets.
pub struct Reader {
    link: Arc<Link>,
    waiting: Vec<u8>,
}

impl Reader {
    pub(super) const fn new(link: Arc<Link>) -> Self {
        Self {
            link,
            waiting: Vec::new(),
        }
    }

    /// The next packet, or `None` once the phone has ended the link. A line
    /// that is no packet is passed over.
    ///
    /// # Errors
    /// When the link breaks, or a packet is far longer than any there is.
    pub fn packet(&mut self) -> io::Result<Option<Packet>> {
        loop {
            self.decrypt(&[])?;
            while let Some(end) = self.waiting.iter().position(|byte| *byte == b'\n') {
                let line: Vec<u8> = self.waiting.drain(..=end).collect();
                match Packet::read(&line) {
                    Ok(packet) => return Ok(Some(packet)),
                    Err(error) => tracing::debug!(%error, "passing over what is no packet"),
                }
            }
            if self.waiting.len() > 1 << 20 {
                return Err(io::ErrorKind::InvalidData.into());
            }
            let mut received = [0; 1 << 14];
            let length = match (&self.link.tcp).read(&mut received) {
                Ok(0) => return Ok(None),
                Ok(length) => length,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error),
            };
            self.decrypt(&received[..length])?;
        }
    }

    /// Has TLS take in `received`, and keeps what it says.
    fn decrypt(&mut self, mut received: &[u8]) -> io::Result<()> {
        let lock = self.link.tls.lock();
        let mut tls = lock.unwrap_or_else(PoisonError::into_inner);
        loop {
            if !received.is_empty() {
                tls.read_tls(&mut received)?;
            }
            let state = tls.process_new_packets().map_err(io::Error::other)?;
            let before = self.waiting.len();
            self.waiting
                .resize(before + state.plaintext_bytes_to_read(), 0);
            tls.reader().read_exact(&mut self.waiting[before..])?;
            if received.is_empty() {
                return self.link.flush(&mut tls);
            }
        }
    }
}
