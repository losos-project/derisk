//! A file that a phone sends, and where it goes.

use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read},
    net::{SocketAddr, TcpStream},
    path::{Path, PathBuf},
    time::Duration,
};

use rustls::{StreamOwned, pki_types::CertificateDer};

use super::{Error, identity::Identity, packet::Packet, tls::Tls};

/// A file that is offered.
pub struct Offer {
    name: String,
    port: u16,
    length: Option<u64>,
}

impl Offer {
    /// What `packet` offers, if it offers a file.
    #[must_use]
    pub fn of(packet: &Packet) -> Option<Self> {
        let (port, length) = packet.payload()?;
        Some(Self {
            name: Self::safe(packet.text("filename").unwrap_or_default()),
            port,
            length,
        })
    }

    /// A name that stays in its folder and is not hidden there.
    fn safe(name: &str) -> String {
        let last = name.rsplit(['/', '\\']).next().unwrap_or_default();
        let plain: String = last.chars().filter(|letter| !letter.is_control()).collect();
        let shown = plain.trim().trim_start_matches('.');
        // File systems take 255 bytes, and a number may have to fit too. A
        // name is cut at its start, which leaves its ending as it is.
        let mut start = shown.len().saturating_sub(200);
        while !shown.is_char_boundary(start) {
            start += 1;
        }
        match shown[start..].trim_start_matches('.') {
            "" => "file".to_owned(),
            name => name.to_owned(),
        }
    }

    /// Fetches it from the phone at `phone`, which has to show
    /// `certificate`, into `folder`, and gives the name it has there.
    ///
    /// # Errors
    /// When the phone stops before the end, or the disk is full.
    pub fn fetch(
        &self,
        identity: &Identity,
        phone: SocketAddr,
        certificate: CertificateDer<'static>,
        folder: &Path,
    ) -> Result<String, Error> {
        let mut address = phone;
        address.set_port(self.port);
        let tcp = TcpStream::connect_timeout(&address, Duration::from_secs(10))?;
        tcp.set_read_timeout(Some(Duration::from_secs(60)))?;
        tcp.set_write_timeout(Some(Duration::from_secs(60)))?;
        let tls = Tls::payload(identity, certificate, address.ip())?;
        let mut from = StreamOwned::new(tls, tcp);
        fs::create_dir_all(folder)?;
        let (file, path) = self.place(folder)?;
        let kept = self.receive(&mut from, file);
        if let Err(error) = kept {
            let _ = fs::remove_file(&path);
            return Err(error.into());
        }
        let name = path.file_name().unwrap_or_default();
        Ok(name.to_string_lossy().into_owned())
    }

    /// A new file in `folder`, with a number in its name if there is one of
    /// that name already.
    fn place(&self, folder: &Path) -> io::Result<(File, PathBuf)> {
        let whole = Path::new(&self.name);
        let stem = whole.file_stem().unwrap_or_default().to_string_lossy();
        let ending = whole.extension().map(|ending| ending.to_string_lossy());
        let ending = ending.map_or_else(String::new, |ending| format!(".{ending}"));
        for number in 1..1000 {
            let path = folder.join(if number == 1 {
                self.name.clone()
            } else {
                format!("{stem} ({number}){ending}")
            });
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(file) => return Ok((file, path)),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error),
            }
        }
        Err(io::ErrorKind::AlreadyExists.into())
    }

    /// Takes in as much as was announced. Phones end the connection without
    /// saying so in TLS, so less than that is a file cut short.
    fn receive(&self, from: &mut impl Read, mut file: File) -> io::Result<()> {
        let most = self.length.unwrap_or(u64::MAX);
        match (io::copy(&mut from.take(most), &mut file), self.length) {
            (Ok(length), Some(whole)) if length < whole => Err(io::ErrorKind::UnexpectedEof.into()),
            (Ok(_), _) => Ok(()),
            (Err(error), None) if error.kind() == io::ErrorKind::UnexpectedEof => Ok(()),
            (Err(error), _) => Err(error),
        }
    }
}

#[cfg(test)]
mod tests;
