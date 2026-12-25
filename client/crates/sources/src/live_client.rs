//! The running match from League's Live Client Data API (`https://127.0.0.1:2999`), trusting
//! only Riot's root certificate, which ships inside the binary so nothing needs installing.

use std::{io, time::Duration};

use riemann_core::source::{GameSource, SourceError};
use ureq::{
    Agent,
    config::IpFamily,
    tls::{Certificate, RootCerts, TlsConfig},
};

use crate::http;

const URL: &str = "https://127.0.0.1:2999/liveclientdata/allgamedata";
const EVENTS: &str = "https://127.0.0.1:2999/liveclientdata/eventdata";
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

    fn get(&self, url: &str) -> Result<serde_json::Value, SourceError> {
        match self.agent.get(url).call() {
            // What has the port does not speak TLS, or not with Riot's certificate.
            Err(ureq::Error::Io(e)) if e.kind() == io::ErrorKind::InvalidData => {
                Err(SourceError::Invalid(format!("not the game: {e}")))
            }
            sent => http::json(sent),
        }
    }
}

impl GameSource for LiveClient {
    fn read(&mut self) -> Result<serde_json::Value, SourceError> {
        let mut game: serde_json::Value = self.get(URL)?;
        if game["gameData"]["gameMode"] == "CHERRY"
            && !game["events"]["Events"].is_array()
            && let Ok(events) = self.get(EVENTS)
            && events["Events"].is_array()
        {
            game["events"] = events;
        }
        Ok(game)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_embedded_riot_certificate_parses() {
        assert!(LiveClient::new().is_ok());
    }

    #[test]
    fn a_program_that_took_the_port_of_the_game_is_not_a_game_still_loading() {
        let port = http::tests::serve_once("HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\n\r\n");
        let client = LiveClient::new().expect("the certificate parses");
        let read = client.get(&format!("https://127.0.0.1:{port}/"));
        assert!(matches!(read, Err(SourceError::Invalid(_))), "{read:?}");
    }
}
