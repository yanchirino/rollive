use std::time::Duration;

use rollive_setup::SrtSettings;

const SCHEME: &str = "srt://";
const PATH_OR_QUERY: [char; 2] = ['/', '?'];

/// An SRT listener to call: `url` is `srt://host:port`, an empty `passphrase` sends in clear.
#[derive(Clone, PartialEq, Eq)]
pub struct SrtEndpoint {
    pub url: String,
    pub stream_id: String,
    pub passphrase: String,
    pub latency: Duration,
}

impl SrtEndpoint {
    /// `host:port` of the listener, when the URL names one.
    pub fn address(&self) -> Option<&str> {
        let url = self.url.trim();
        let rest = url
            .get(..SCHEME.len())
            .filter(|scheme| scheme.eq_ignore_ascii_case(SCHEME))
            .map(|_| &url[SCHEME.len()..])?;
        let address = rest.split(PATH_OR_QUERY).next()?;
        let (host, port) = address.rsplit_once(':')?;
        (!host.is_empty() && port.parse::<u16>().is_ok()).then_some(address)
    }

    pub fn encrypted(&self) -> bool {
        !self.passphrase.is_empty()
    }

    /// Whether a handshake can be attempted at all.
    pub fn is_valid(&self) -> bool {
        self.address().is_some()
            && (!self.encrypted() || SrtSettings::PASSPHRASE_LEN.contains(&self.passphrase.len()))
    }
}

impl std::fmt::Debug for SrtEndpoint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SrtEndpoint")
            .field("url", &self.url)
            .field("stream_id", &self.stream_id)
            .field("latency", &self.latency)
            .finish_non_exhaustive()
    }
}
