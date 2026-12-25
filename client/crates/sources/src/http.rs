//! The `ureq` agents the HTTP sources share, and their error mapping.

use std::{io, time::Duration};

use riemann_core::source::SourceError;
use serde::de::DeserializeOwned;
use ureq::{Agent, Body, config::IpFamily, http::Response, tls::TlsConfig};

/// Connecting takes three round trips: longer than this and nobody is there.
const CONNECT_TIMEOUT: Duration = Duration::from_millis(2500);

/// A pooled connection idle this long is dropped instead of reused: Uvicorn closes idle ones
/// after 5 s, and a request on a socket the server closed fails instead of reconnecting.
const IDLE_AGE: Duration = Duration::from_secs(4);

/// No proxy from the environment and no redirects: the client only talks to its own services.
pub(crate) fn agent(timeout: Duration, ip_family: IpFamily, tls: Option<TlsConfig>) -> Agent {
    let mut config = Agent::config_builder()
        .proxy(None)
        .max_redirects(0)
        .no_delay(true)
        .max_idle_age(IDLE_AGE)
        .ip_family(ip_family)
        .timeout_connect(Some(CONNECT_TIMEOUT.min(timeout)))
        .timeout_global(Some(timeout));
    if let Some(tls) = tls {
        config = config.tls_config(tls);
    }
    config.build().into()
}

/// The JSON body of a 2xx answer. A redirect is an answer too (none are followed): its status
/// is the error.
pub(crate) fn json<T: DeserializeOwned>(sent: Result<Response<Body>, ureq::Error>) -> Result<T, SourceError> {
    let mut response = sent.map_err(error)?;
    let status = response.status();
    if !status.is_success() {
        return Err(SourceError::Status(status.as_u16()));
    }
    response.body_mut().read_json().map_err(error)
}

fn error(error: ureq::Error) -> SourceError {
    match error {
        ureq::Error::Timeout(_) => SourceError::Timeout,
        ureq::Error::Io(ref e) | ureq::Error::Decompress(_, ref e) if e.kind() == io::ErrorKind::TimedOut => {
            SourceError::Timeout
        }
        ureq::Error::StatusCode(status) => SourceError::Status(status),
        ureq::Error::Json(error) => SourceError::Invalid(error.to_string()),
        ureq::Error::BodyExceedsLimit(limit) => SourceError::Invalid(format!("body over {limit} bytes")),
        // The service answered, or the address names one, in a way the client cannot use.
        ureq::Error::BadUri(_)
        | ureq::Error::Http(_)
        | ureq::Error::Protocol(_)
        | ureq::Error::Decompress(..)
        | ureq::Error::LargeResponseHeader(..)
        | ureq::Error::TooManyRedirects
        | ureq::Error::RedirectFailed
        | ureq::Error::RequireHttpsOnly(_)
        | ureq::Error::Tls(_)
        | ureq::Error::Pem(_)
        | ureq::Error::Rustls(_) => SourceError::Invalid(error.to_string()),
        ureq::Error::Io(_)
        | ureq::Error::HostNotFound
        | ureq::Error::ConnectionFailed
        | ureq::Error::InvalidProxyUrl
        | ureq::Error::ConnectProxyFailed(_) => SourceError::Unavailable(error.to_string()),
        // `ureq::Error` is non-exhaustive, and some variants exist only under features this
        // crate does not enable.
        other => SourceError::Unavailable(other.to_string()),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::{
        io::{Read, Write},
        net::TcpListener,
        thread,
    };

    use super::*;

    /// Answers one request on a free loopback port with `answer`; the port.
    pub(crate) fn serve_once(answer: &'static str) -> u16 {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a free port");
        let port = listener.local_addr().expect("bound").port();
        thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("the request");
            let mut request = [0; 4096];
            let read = stream.read(&mut request).expect("read");
            assert!(read > 0, "an empty request");
            stream.write_all(answer.as_bytes()).expect("answered");
        });
        port
    }

    #[test]
    fn a_redirect_is_its_status_not_its_body() {
        let port = serve_once("HTTP/1.1 302 Found\r\nLocation: /elsewhere\r\nContent-Length: 2\r\n\r\n{}");
        let agent = agent(Duration::from_secs(2), IpFamily::Any, None);
        let read: Result<serde_json::Value, _> = json(agent.get(format!("http://127.0.0.1:{port}/health")).call());
        assert!(matches!(read, Err(SourceError::Status(302))), "{read:?}");
    }
}
