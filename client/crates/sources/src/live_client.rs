//! The running match from League's Live Client Data API (`https://127.0.0.1:2999`), trusting
//! only Riot's root certificate, which ships inside the binary so nothing needs installing.

use std::time::Duration;

use riemann_core::source::{GameSource, SourceError};
use ureq::{
    Agent,
    config::IpFamily,
    tls::{Certificate, RootCerts, TlsConfig},
};

use crate::http;

const URL: &str = "https://127.0.0.1:2999/liveclientdata/allgamedata";
/// The game answers locally in a few ms; a slower answer is a loading screen, read again in 1 s.
const TIMEOUT: Duration = Duration::from_millis(800);
/// Riot's public "LoL Game Engineering Certificate Authority" (valid until 2043), as published
/// for the Live Client Data API.
const RIOT_ROOT_CA: &[u8] = include_bytes!("../certs/riot-games-root-ca.pem");

#[derive(Debug)]
pub(crate) struct LiveClient {
    agent: Agent,
}

impl LiveClient {
    pub(crate) fn new() -> Result<Self, SourceError> {
        let certificate =
            Certificate::from_pem(RIOT_ROOT_CA).map_err(|e| SourceError::Invalid(format!("Riot CA: {e}")))?;
        let tls = TlsConfig::builder().root_certs(RootCerts::new_with_certs(&[certificate])).build();
        Ok(Self { agent: http::agent(TIMEOUT, IpFamily::Any, Some(tls)) })
    }
}

impl GameSource for LiveClient {
    fn read(&mut self) -> Result<serde_json::Value, SourceError> {
        http::json(self.agent.get(URL).call())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_embedded_riot_certificate_parses() {
        assert!(LiveClient::new().is_ok());
    }
}
