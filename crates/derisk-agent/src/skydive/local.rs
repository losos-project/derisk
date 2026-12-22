//! The only servers Skydive talks to, and how: it hands them pictures of the
//! person's screen and their voice.

use std::{net::IpAddr, time::Duration};

use ureq::http::Uri;

/// HTTP to this computer and the network around it.
pub struct LocalHttp;

impl LocalHttp {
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
        let host = authority.host().to_ascii_lowercase();
        let host = host.trim_start_matches('[').trim_end_matches(']');
        matches!(uri.scheme_str(), Some("http" | "https"))
            && !authority.as_str().contains('@')
            && host
                .parse()
                .map_or_else(|_| Self::is_local_name(host), Self::is_private)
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
    /// and a redirect could take it anywhere.
    #[must_use]
    pub fn client(timeout: Duration) -> ureq::Agent {
        ureq::Agent::config_builder()
            .proxy(None)
            .max_redirects(0)
            .http_status_as_error(false)
            .timeout_global(Some(timeout))
            .build()
            .new_agent()
    }

    /// Whether a server answers at `url`, whatever it says.
    #[must_use]
    pub fn answers(url: &str) -> bool {
        let client = Self::client(Duration::from_millis(800));
        client.get(url).call().is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::LocalHttp;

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
