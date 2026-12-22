//! The recommender HTTP API, over a pool of keep-alive connections.

use std::time::Duration;

use riemann_core::{
    api::{
        AugmentsRequest, AugmentsResponse, GameMode, Health, ItemsRequest, ItemsResponse, LiveMapping, ResolveRequest,
        Resolved,
    },
    source::{Backend, SourceError},
};
use serde::{Serialize, de::DeserializeOwned};
use ureq::{Agent, config::IpFamily, http::Uri};

use crate::http;

/// On the same machine a request that takes longer is a stalled service: the overlay is better
/// off retrying on its next cycle than waiting.
const LOCAL_TIMEOUT: Duration = Duration::from_secs(1);
/// A hosted backend is shared and small: an answer takes 1 to 2 s, and 3 s while it syncs its
/// catalog. One given up on is work it does for nothing.
const REMOTE_TIMEOUT: Duration = Duration::from_secs(6);

#[derive(Debug)]
pub(crate) struct HttpBackend {
    agent: Agent,
    base: String,
    /// A hosted backend's access key, sent with every request.
    key: Option<String>,
}

const KEY_HEADER: &str = "X-Riemann-Key";

impl HttpBackend {
    /// `base` like `http://127.0.0.1:8000` (Docker on this machine) or `https://riemann.example`
    /// (hosted; verified against the public web roots).
    pub(crate) fn new(base: &str, key: &str) -> Self {
        let host = Host::of(base);
        let timeout = if host == Host::Remote { REMOTE_TIMEOUT } else { LOCAL_TIMEOUT };
        // Windows tries `localhost` as ::1 first, and a backend listening on 127.0.0.1 only
        // answers that after the whole timeout.
        let family = if host == Host::Localhost { IpFamily::Ipv4Only } else { IpFamily::Any };
        Self {
            agent: http::agent(timeout, family, None),
            base: base.trim().trim_end_matches('/').to_owned(),
            key: Some(key.trim()).filter(|key| !key.is_empty()).map(str::to_owned),
        }
    }

    fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, SourceError> {
        let request = self.agent.get(format!("{}{path}", self.base));
        http::json(match &self.key {
            Some(key) => request.header(KEY_HEADER, key).call(),
            None => request.call(),
        })
    }

    fn post<T: DeserializeOwned>(&self, path: &str, body: &impl Serialize) -> Result<T, SourceError> {
        let request = self.agent.post(format!("{}{path}", self.base));
        http::json(match &self.key {
            Some(key) => request.header(KEY_HEADER, key).send_json(body),
            None => request.send_json(body),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Host {
    Localhost,
    /// A loopback address.
    Loopback,
    /// Anything else, an address that does not parse included.
    Remote,
}

impl Host {
    fn of(base: &str) -> Self {
        let Ok(uri) = base.trim().parse::<Uri>() else { return Self::Remote };
        let host = uri.host().unwrap_or_default();
        let bare = host.strip_prefix('[').and_then(|h| h.strip_suffix(']')).unwrap_or(host);
        if bare.trim_end_matches('.').eq_ignore_ascii_case("localhost") {
            Self::Localhost
        } else if bare.parse::<std::net::IpAddr>().is_ok_and(|ip| ip.is_loopback()) {
            Self::Loopback
        } else {
            Self::Remote
        }
    }
}

impl Backend for HttpBackend {
    fn health(&self) -> Result<Health, SourceError> {
        self.get("/health")
    }

    fn mapping(&self, mode: GameMode) -> Result<LiveMapping, SourceError> {
        match mode {
            GameMode::AramMayhem => self.get(&format!("/v1/catalog/live-mapping?mode={}", mode.as_str())),
            GameMode::Arena => self.get("/v1/arena/catalog"),
        }
    }

    fn arena(&self, request: &riemann_core::arena::Request) -> Result<riemann_core::arena::Decision, SourceError> {
        self.post("/v1/arena/recommend", request)
    }

    fn resolve_augment(&self, request: &ResolveRequest<'_>) -> Result<Resolved, SourceError> {
        self.post("/v1/resolve/augment", request)
    }

    fn items(&self, request: &ItemsRequest<'_>) -> Result<ItemsResponse, SourceError> {
        self.post("/v1/recommend/items", request)
    }

    fn augments(&self, request: &AugmentsRequest<'_>) -> Result<AugmentsResponse, SourceError> {
        self.post("/v1/recommend/augments", request)
    }
}

#[cfg(test)]
mod tests {
    use super::{Host, HttpBackend};

    #[test]
    fn a_blank_key_sends_no_header() {
        assert_eq!(HttpBackend::new("http://127.0.0.1:8000", "  ").key, None);
        assert_eq!(HttpBackend::new("https://riemann.example", " k1 ").key.as_deref(), Some("k1"));
    }

    #[test]
    fn local_hosts_get_the_short_timeout() {
        for url in ["http://localhost:8000/", "http://LOCALHOST.:8000", "http://user@localhost:8000"] {
            assert_eq!(Host::of(url), Host::Localhost, "{url}");
        }
        for url in ["http://127.0.0.1:8000", "http://[::1]:8000", "http://127.3.2.1"] {
            assert_eq!(Host::of(url), Host::Loopback, "{url}");
        }
        for url in [
            "https://riemann.example",
            "http://192.168.0.10:8000",
            "https://localhost.example.com",
            "http://[2001:db8::1]:80",
            "http://127.0.0.1:pass@riemann.example",
            "http://[::1",
        ] {
            assert_eq!(Host::of(url), Host::Remote, "{url}");
        }
    }
}
