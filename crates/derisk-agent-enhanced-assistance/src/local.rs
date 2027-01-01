//! The only servers Enhanced Assistance talks to, and how: it hands them pictures of the
//! person's screen and their voice.

use derisk_words::t;
use std::{net::IpAddr, time::Duration};

use tracing::warn;
use ureq::{
    http::{Uri, uri::Authority},
    tls::{RootCerts, TlsConfig},
};

/// HTTP to this computer, and HTTPS to the network around it.
pub struct LocalHttp;

impl LocalHttp {
    /// Refuses `url`, in words for the person, unless it leads to this
    /// computer or, over HTTPS, to one [`Self::reaches`].
    ///
    /// # Errors
    /// When `url` is refused, with why.
    pub fn check(url: &str) -> Result<(), String> {
        let uri: Uri = url.parse().unwrap_or_default();
        if !Self::reaches(url) {
            Err(t!(
                "Enhanced Assistance only uses servers on this computer or its own network, \
                 not %{url}",
                url
            ))
        } else if uri.scheme_str() == Some("https") || Self::is_here(url) {
            Ok(())
        } else {
            // Anyone on the network could read and answer plain HTTP.
            Err(t!(
                "Enhanced Assistance needs an https:// address for a server on another \
                 computer, not %{url}",
                url
            ))
        }
    }

    /// Whether `url` leads to this computer.
    #[must_use]
    pub fn is_here(url: &str) -> bool {
        let uri: Uri = url.parse().unwrap_or_default();
        let host = uri.authority().map(Self::host).unwrap_or_default();
        host == "localhost" || host.parse().is_ok_and(|ip: IpAddr| ip.is_loopback())
    }

    /// Whether `url` is on this computer, a private network or a tailnet. It
    /// is read as the client reads it, so the two cannot disagree on where
    /// it leads.
    #[must_use]
    pub fn reaches(url: &str) -> bool {
        let Ok(uri) = url.parse::<Uri>() else {
            return false;
        };
        let Some(authority) = uri.authority() else {
            return false;
        };
        let host = Self::host(authority);
        matches!(uri.scheme_str(), Some("http" | "https"))
            && !authority.as_str().contains('@')
            && host
                .parse()
                .map_or_else(|_| Self::is_local_name(&host), Self::is_private)
    }

    /// The name or the address in `authority`, without an IPv6 one's brackets.
    fn host(authority: &Authority) -> String {
        let host = authority.host().to_ascii_lowercase();
        host.trim_matches(['[', ']']).to_owned()
    }

    /// Names no public DNS server answers for.
    fn is_local_name(host: &str) -> bool {
        let label = host.rsplit('.').next().unwrap_or_default();
        host == "localhost"
            || (host.contains('.') && matches!(label, "local" | "lan" | "internal"))
            || host.ends_with(".home.arpa")
    }

    fn is_private(ip: IpAddr) -> bool {
        match ip {
            IpAddr::V4(ip) => {
                let [first, second, ..] = ip.octets();
                let tailnet = first == 100 && (64..128).contains(&second);
                ip.is_loopback() || ip.is_private() || tailnet
            }
            IpAddr::V6(ip) => ip.is_loopback() || ip.is_unique_local(),
        }
    }

    /// A client that goes straight there: a proxy would see what it sends,
    /// and a redirect could take it anywhere. It trusts the certificates the
    /// system does, with those its owner added for a server of their own.
    #[must_use]
    pub fn client(timeout: Duration) -> ureq::Agent {
        let certificates = RootCerts::PlatformVerifier;
        let tls = TlsConfig::builder().root_certs(certificates).build();
        ureq::Agent::config_builder()
            .tls_config(tls)
            .proxy(None)
            .max_redirects(0)
            .http_status_as_error(false)
            .timeout_global(Some(timeout))
            .build()
            .new_agent()
    }

    /// Whether a server answers at `url`, whatever it says. The log has why
    /// not, such as a certificate the system does not trust.
    #[must_use]
    pub fn answers(url: &str) -> bool {
        let client = Self::client(Duration::from_millis(800));
        let answer = client.get(url).call();
        answer
            .inspect_err(|error| warn!(%error, "{url} does not answer"))
            .is_ok()
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use ureq::tls::RootCerts;

    use super::LocalHttp;

    #[test]
    fn another_computer_is_only_used_over_https() {
        for url in [
            "http://localhost:11434/v1",
            "http://127.0.0.1:8178/inference",
            "http://[::1]:11434/v1",
            "https://losos-box.local/v1",
            "https://192.168.1.20:8443/inference",
        ] {
            assert_eq!(LocalHttp::check(url), Ok(()), "{url}");
        }
        for url in [
            "http://losos-box.local:11434/v1",
            "HTTP://192.168.1.20/v1",
            "http://[fd12:3456::1]/v1",
            "http://localhost.lan/v1",
        ] {
            let why = LocalHttp::check(url).unwrap_err();
            assert!(why.contains("https://"), "{why}");
        }
        assert!(LocalHttp::check("https://api.example.com/v1").is_err());
    }

    #[test]
    fn it_trusts_what_the_system_trusts() {
        let client = LocalHttp::client(Duration::from_secs(1));
        let trusted = client.config().tls_config().root_certs();
        assert!(matches!(trusted, RootCerts::PlatformVerifier));
    }

    #[test]
    fn this_computer_and_private_networks_are_local() {
        for url in [
            "http://localhost:11434/v1",
            "http://127.0.0.1:8178/inference",
            "http://[::1]:11434/v1",
            "http://[fd12:3456::1]/v1",
            "http://192.168.1.20/v1",
            "http://172.31.0.1/v1",
            "http://100.101.102.103/v1",
            "https://losos-box.local/v1",
            "http://box.home.arpa/v1",
        ] {
            assert!(LocalHttp::reaches(url), "{url}");
        }
    }

    #[test]
    fn nothing_that_only_looks_local_is() {
        for url in [
            "https://api.example.com/v1",
            "http://10.0.0.1.example.com/v1",
            "http://127.0.0.1:80@example.com/v1",
            "http://localhost.example.com/v1",
            "http://evil.box/v1",
            "http://172.32.0.1/v1",
            "http://100.128.0.1/v1",
            "http://8.8.8.8/v1",
            "http://[2001:db8::1]/v1",
            "ftp://127.0.0.1/v1",
            "127.0.0.1",
        ] {
            assert!(!LocalHttp::reaches(url), "{url}");
        }
    }
}
