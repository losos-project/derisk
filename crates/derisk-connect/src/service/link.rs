//! The connection to one phone: packets over TLS over TCP. One thread
//! receives while any other sends, and neither ever polls.

mod reader;

use std::{
    io::{self, Write},
    net::{Shutdown, SocketAddr, TcpStream},
    sync::{Arc, Mutex, PoisonError},
    time::Duration,
};

pub use reader::Reader;
use rustix::net::sockopt;
use rustls::{ServerConnection, pki_types::CertificateDer};

use super::{
    Error,
    identity::Identity,
    packet::{Kind, Packet},
    tls::Tls,
};

/// A connection to a phone.
pub struct Link {
    tcp: TcpStream,
    tls: Mutex<ServerConnection>,
    certificate: CertificateDer<'static>,
}

impl Link {
    /// Calls `phone`, whose certificate has to be `expected` if it is paired,
    /// and gives the link, its reader and who the phone says it is.
    ///
    /// # Errors
    /// When it does not answer, or is not that phone.
    pub fn open(
        address: SocketAddr,
        identity: &Identity,
        phone: &str,
        expected: Option<CertificateDer<'static>>,
    ) -> Result<(Arc<Self>, Reader, Packet), Error> {
        let patience = Duration::from_secs(10);
        let mut tcp = TcpStream::connect_timeout(&address, patience)?;
        tcp.set_nodelay(true)?;
        tcp.set_read_timeout(Some(patience))?;
        tcp.set_write_timeout(Some(patience))?;
        tcp.write_all(&identity.hello(phone).line())?;

        let mut tls = Tls::link(identity, expected)?;
        while tls.is_handshaking() {
            tls.complete_io(&mut tcp)?;
        }
        let shown = tls.peer_certificates().and_then(<[_]>::first);
        let certificate = shown.ok_or(Error::Certificate)?.clone().into_owned();
        let link = Arc::new(Self {
            tcp,
            tls: Mutex::new(tls),
            certificate,
        });

        link.send(&identity.packet())?;
        let mut reader = Reader::new(link.clone());
        let theirs = reader.packet()?.ok_or(Error::Identity)?;
        let known = theirs.kind() == Some(Kind::Identity)
            && theirs.text("deviceId") == Some(phone)
            && theirs.number("protocolVersion") >= Some(Identity::version());
        if !known {
            return Err(Error::Identity);
        }
        Ok((link, reader, theirs))
    }

    /// Has the reader wait `patience` for a packet.
    ///
    /// # Errors
    /// When the phone is gone.
    pub fn wait(&self, patience: Duration) -> io::Result<()> {
        // The kernel takes nothing as for ever.
        let least = Duration::from_millis(1);
        self.tcp.set_read_timeout(Some(patience.max(least)))
    }

    /// Whether `error` is only that no packet came in time.
    #[must_use]
    pub fn waited(error: &io::Error) -> bool {
        matches!(
            error.kind(),
            io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
        )
    }

    /// Has the reader wait as long as it takes. The kernel asks a silent
    /// phone whether it is there, and ends the link if it is not.
    ///
    /// # Errors
    /// When the phone is gone.
    pub fn wait_forever(&self) -> io::Result<()> {
        sockopt::set_socket_keepalive(&self.tcp, true)?;
        sockopt::set_tcp_keepidle(&self.tcp, Duration::from_secs(30))?;
        sockopt::set_tcp_keepintvl(&self.tcp, Duration::from_secs(10))?;
        sockopt::set_tcp_keepcnt(&self.tcp, 3)?;
        self.tcp.set_read_timeout(None)
    }

    /// Sends `packet`.
    ///
    /// # Errors
    /// When the phone is gone.
    pub fn send(&self, packet: &Packet) -> io::Result<()> {
        let mut tls = self.tls.lock().unwrap_or_else(PoisonError::into_inner);
        tls.writer().write_all(&packet.line())?;
        self.flush(&mut tls)
    }

    fn flush(&self, tls: &mut ServerConnection) -> io::Result<()> {
        while tls.wants_write() {
            tls.write_tls(&mut &self.tcp)?;
        }
        Ok(())
    }

    /// Ends the connection, which wakes its reader.
    pub fn close(&self) {
        // One that the phone has ended already cannot be ended again.
        let _ = self.tcp.shutdown(Shutdown::Both);
    }

    /// The certificate the phone showed.
    #[must_use]
    pub const fn certificate(&self) -> &CertificateDer<'static> {
        &self.certificate
    }

    /// Where the phone is.
    ///
    /// # Errors
    /// When it is gone.
    pub fn address(&self) -> io::Result<SocketAddr> {
        self.tcp.peer_addr()
    }
}

#[cfg(test)]
mod tests;
