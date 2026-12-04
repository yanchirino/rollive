const SCHEME: &str = "://";
const PORTS: [(&str, u16); 4] = [("rtmp", 1935), ("rtmps", 443), ("https", 443), ("http", 80)];

/// TCP host and port a destination URL connects to; `None` for UDP schemes such as SRT.
pub fn endpoint(url: &str) -> Option<(String, u16)> {
    let (scheme, rest) = url.trim().split_once(SCHEME)?;
    let scheme = scheme.to_ascii_lowercase();
    let default = PORTS.iter().find(|(name, _)| *name == scheme)?.1;
    let authority = rest.split(['/', '?']).next()?;
    match authority.rsplit_once(':') {
        Some((host, port)) => Some((host.to_string(), port.parse().ok()?)),
        None => Some((authority.to_string(), default)),
    }
}
