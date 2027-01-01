//! Asking over the network.

use std::time::Duration;

use ureq::{
    Agent, Body, Proxy,
    http::Response,
    tls::{RootCerts, TlsConfig},
};

use crate::{Address, Answer, Fault, Web};

/// The way to the internet: directly, or through a proxy and no other way.
#[derive(Clone, Debug)]
pub struct Wire {
    agent: Agent,
}

impl Wire {
    /// Connects through `proxy` when there is one, such as Tor's.
    ///
    /// # Errors
    /// When `proxy` is no address of a proxy: it is never left out.
    pub fn new(proxy: Option<&str>) -> Result<Self, Fault> {
        let unusable = |error: ureq::Error| Fault::Unreachable("Tor".into(), error.to_string());
        let proxy = proxy.map(Proxy::new).transpose().map_err(unusable)?;
        // Tor answers once it has built a way through, which takes longer.
        let patience = Duration::from_secs(if proxy.is_some() { 90 } else { 20 });
        let tls = TlsConfig::builder().root_certs(RootCerts::PlatformVerifier);
        let config = Agent::config_builder()
            .https_only(true)
            .tls_config(tls.build())
            .timeout_global(Some(patience))
            .user_agent("derisk-store")
            .http_status_as_error(false)
            // Each step is looked at before it is taken.
            .max_redirects(0)
            .max_redirects_will_error(false);
        let config = match proxy {
            Some(proxy) => config.proxy(Some(proxy)),
            // ureq's own choice, which is HTTPS_PROXY where one is set.
            None => config,
        };
        Ok(Self {
            agent: config.build().into(),
        })
    }

    fn ask(&self, address: &Address) -> Result<Response<Body>, Fault> {
        let answer = self.agent.get(address.to_string()).call();
        answer.map_err(|error| Fault::Unreachable(address.host().into(), error.to_string()))
    }
}

impl Web for Wire {
    fn get(&self, address: &Address, most: u64) -> Result<Answer, Fault> {
        let mut at = address.clone();
        // As many times as a server may send it elsewhere.
        for _ in 0..5 {
            let answer = self.ask(&at)?;
            let status = answer.status();
            if status.is_redirection() {
                let to = answer.headers().get("location");
                let to = to.and_then(|to| at.join(to.to_str().ok()?));
                at = to.ok_or_else(|| Fault::Unread(at.host().into()))?;
                continue;
            }
            if !status.is_success() {
                return Err(Fault::Refused(at.host().into(), status.as_u16()));
            }
            let body = answer.into_body().into_with_config().limit(most);
            let bytes = body.read_to_vec();
            let bytes = bytes.map_err(|_| Fault::Unread(at.host().into()))?;
            return Ok(Answer::new(at, bytes));
        }
        Err(Fault::Unread(at.host().into()))
    }
}
