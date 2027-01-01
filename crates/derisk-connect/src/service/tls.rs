//! How this computer does TLS with phones.

use std::{net::IpAddr, sync::Arc};

use rustls::{
    ClientConfig, ClientConnection, ServerConfig, ServerConnection,
    crypto::{CryptoProvider, aws_lc_rs},
    pki_types::{CertificateDer, ServerName},
    version::{TLS12, TLS13},
};

use super::{Error, identity::Identity, trust::Trust};

/// This computer's end of a TLS connection.
pub struct Tls;

impl Tls {
    /// The end of a link, where KDE Connect has whoever calls be TLS's
    /// server. A paired phone's certificate has to be `expected`.
    ///
    /// # Errors
    /// When this computer's own certificate does not do.
    pub fn link(
        identity: &Identity,
        expected: Option<CertificateDer<'static>>,
    ) -> Result<ServerConnection, Error> {
        let provider = Self::provider();
        let trust = Arc::new(Trust::new(provider.clone(), expected));
        let config = ServerConfig::builder_with_provider(provider)
            .with_protocol_versions(&[&TLS13, &TLS12])?
            .with_client_cert_verifier(trust)
            .with_single_cert(vec![identity.certificate()], identity.key())?;
        Ok(ServerConnection::new(Arc::new(config))?)
    }

    /// The end of a connection that a file comes over from the phone at
    /// `address`, whose certificate has to be `expected`.
    ///
    /// # Errors
    /// When this computer's own certificate does not do.
    pub fn payload(
        identity: &Identity,
        expected: CertificateDer<'static>,
        address: IpAddr,
    ) -> Result<ClientConnection, Error> {
        let provider = Self::provider();
        let trust = Arc::new(Trust::new(provider.clone(), Some(expected)));
        let config = ClientConfig::builder_with_provider(provider)
            .with_protocol_versions(&[&TLS13, &TLS12])?
            .dangerous()
            .with_custom_certificate_verifier(trust)
            .with_client_auth_cert(vec![identity.certificate()], identity.key())?;
        let name = ServerName::from(address);
        Ok(ClientConnection::new(Arc::new(config), name)?)
    }

    fn provider() -> Arc<CryptoProvider> {
        Arc::new(aws_lc_rs::default_provider())
    }
}
