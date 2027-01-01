//! Who this computer is to phones: an ID, a certificate and its key, made
//! once, and the name that Settings gives the computer.

use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    os::unix::fs::OpenOptionsExt,
    path::Path,
};

use rcgen::{CertificateParams, DnType, KeyPair};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    Error,
    packet::{Kind, Packet},
};

/// What is kept between starts.
#[derive(Deserialize, Serialize)]
struct Kept {
    id: String,
    certificate: Vec<u8>,
    key: Vec<u8>,
}

impl Kept {
    /// A new ID with a certificate of its own, as KDE Connect makes them.
    fn new() -> Result<Self, rcgen::Error> {
        let id = Uuid::new_v4().simple().to_string();
        let key = KeyPair::generate()?;
        let mut params = CertificateParams::default();
        let name = &mut params.distinguished_name;
        name.push(DnType::CommonName, id.as_str());
        name.push(DnType::OrganizationName, "KDE");
        name.push(DnType::OrganizationalUnitName, "Kde connect");
        let certificate = params.self_signed(&key)?;
        Ok(Self {
            id,
            certificate: certificate.der().to_vec(),
            key: key.serialize_der(),
        })
    }

    fn write(&self, file: &Path) -> io::Result<()> {
        let mut to = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(file)?;
        to.write_all(&serde_json::to_vec(self)?)
    }
}

/// Who this computer is.
pub struct Identity {
    kept: Kept,
    name: String,
    laptop: bool,
}

impl Identity {
    /// The one in `folder`, made there the first time.
    ///
    /// # Errors
    /// When it can be neither read nor made.
    pub fn of(folder: &Path, name: String, laptop: bool) -> Result<Self, Error> {
        let file = folder.join("identity.json");
        let kept = match fs::read(&file) {
            Ok(text) => serde_json::from_slice(&text).map_err(io::Error::from)?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                let kept = Kept::new()?;
                kept.write(&file)?;
                kept
            }
            Err(error) => return Err(error.into()),
        };
        Ok(Self { kept, name, laptop })
    }

    /// The ID phones know it by.
    #[must_use]
    pub const fn id(&self) -> &str {
        self.kept.id.as_str()
    }

    /// Its certificate.
    #[must_use]
    pub fn certificate(&self) -> CertificateDer<'static> {
        self.kept.certificate.clone().into()
    }

    /// The certificate's key.
    #[must_use]
    pub fn key(&self) -> PrivateKeyDer<'static> {
        PrivatePkcs8KeyDer::from(self.kept.key.clone()).into()
    }

    /// The packet that opens a connection to `phone`, before TLS. Anyone on
    /// the network can read it, so it does not say what this computer is
    /// called; the phone asks for that again under TLS.
    #[must_use]
    pub fn hello(&self, phone: &str) -> Packet {
        let mut body = self.body("Computer", false);
        body["targetDeviceId"] = json!(phone);
        body["targetProtocolVersion"] = json!(Self::version());
        Packet::new(Kind::Identity, body)
    }

    /// The same under TLS, with what this computer can do.
    #[must_use]
    pub fn packet(&self) -> Packet {
        let mut body = self.body(&self.name, self.laptop);
        body["incomingCapabilities"] = json!(Kind::understood().map(Kind::name));
        body["outgoingCapabilities"] = json!(Kind::sent().map(Kind::name));
        Packet::new(Kind::Identity, body)
    }

    /// The version of the protocol it speaks.
    #[must_use]
    pub const fn version() -> i64 {
        8
    }

    fn body(&self, name: &str, laptop: bool) -> Value {
        json!({
            "deviceId": self.kept.id,
            "deviceName": name,
            "deviceType": if laptop { "laptop" } else { "desktop" },
            "protocolVersion": Self::version(),
        })
    }
}
