//! Asks other computers on the internet: Bambu's, MakerWorld's and GitHub's.

use crate::web::said;
use std::fs;
use std::io::{ErrorKind, Read};
use std::sync::{Arc, LazyLock};
use std::time::Duration;
use ureq::config::{Config, RedirectAuthHeaders};
use ureq::http::Response;
use ureq::tls::{Certificate, PemItem, RootCerts, TlsConfig, parse_pem};
use ureq::{Agent, Body, Error};

/// Who the others' certificates may come from. Debian keeps this list up to date in the container, and Apple in macOS.
const AUTHORITIES: &str =
    if cfg!(target_os = "macos") { "/etc/ssl/cert.pem" } else { "/etc/ssl/certs/ca-certificates.crt" };

fn authorities() -> Vec<Certificate<'static>> {
    let list = fs::read(AUTHORITIES).unwrap_or_default();
    let certificate = |item| match item {
        Ok(PemItem::Certificate(certificate)) => Some(certificate),
        _ => None,
    };
    parse_pem(&list).filter_map(certificate).collect()
}

static TLS: LazyLock<TlsConfig> = LazyLock::new(|| {
    TlsConfig::builder()
        .root_certs(RootCerts::from(authorities()))
        .unversioned_rustls_crypto_provider(Arc::new(rustls::crypto::aws_lc_rs::default_provider()))
        .build()
});

/// What was answered, whatever it is.
pub struct Answer {
    pub status: u16,
    /// Which version of the page it is, or "".
    pub tag: String,
    body: Body,
}

pub struct Client {
    agent: Agent,
}

impl Client {
    /// `patience` is for connecting, and for each time it waits for more.
    pub fn new(name: &str, patience: Duration) -> Self {
        let config = Config::builder()
            .user_agent(name)
            .http_status_as_error(false)
            .tls_config(TLS.clone())
            .timeout_connect(Some(patience))
            .timeout_recv_response(Some(patience))
            .timeout_per_read(Some(patience))
            .timeout_per_write(Some(patience))
            // What signs in to one website is none of another's business
            .redirect_auth_headers(RedirectAuthHeaders::SameHost)
            // It asks a few things and then nothing for a long time
            .max_idle_connections(0)
            .build();
        Self { agent: config.new_agent() }
    }

    pub fn get(&self, address: &str, headers: &[(&str, &str)]) -> Result<Answer, String> {
        let request =
            headers.iter().fold(self.agent.get(address), |request, (name, value)| request.header(*name, *value));
        request.call().map(Answer::from).map_err(|error| why(&error))
    }

    pub fn post(&self, address: &str, headers: &[(&str, &str)], body: &[u8]) -> Result<Answer, String> {
        let request =
            headers.iter().fold(self.agent.post(address), |request, (name, value)| request.header(*name, *value));
        request.send(body).map(Answer::from).map_err(|error| why(&error))
    }
}

impl From<Response<Body>> for Answer {
    fn from(response: Response<Body>) -> Self {
        let tag = response.headers().get("etag").and_then(|tag| tag.to_str().ok()).unwrap_or_default().to_owned();
        Self { status: response.status().as_u16(), tag, body: response.into_body() }
    }
}

impl Answer {
    pub fn is_good(&self) -> bool {
        (200..300).contains(&self.status)
    }

    /// The answer as it comes in, however long it is.
    pub fn reader(self) -> impl Read {
        self.body.into_with_config().limit(u64::MAX).reader()
    }

    /// All of it, or its first `most` bytes.
    pub fn read(self, most: u64) -> Result<Vec<u8>, String> {
        let mut read = Vec::new();
        self.reader().take(most).read_to_end(&mut read).map_err(|error| said(&error))?;
        Ok(read)
    }
}

/// Why there's no answer.
fn why(error: &Error) -> String {
    match error {
        Error::Io(error) if error.kind() != ErrorKind::TimedOut => said(error),
        Error::Io(_) | Error::Timeout(_) => "timed out".to_owned(),
        error => error.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// With none, nobody on the internet would be believed.
    #[test]
    fn this_system_says_who_to_believe() {
        assert!(authorities().len() > 20, "{AUTHORITIES}");
    }
}
