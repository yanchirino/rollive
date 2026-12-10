use std::fmt;

use rollive_setup::Platform;
use uuid::Uuid;

/// What a keychain entry holds; its text form is the entry's name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecretName {
    StreamKey(Uuid),
    AccountToken(Platform),
    RefreshToken(Platform),
    CloudflareTunnel,
    RemotePassword,
    McpToken,
}

impl fmt::Display for SecretName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StreamKey(id) => write!(f, "{id}"),
            Self::AccountToken(platform) => write!(f, "oauth-{}", platform.slug()),
            Self::RefreshToken(platform) => write!(f, "oauth-{}-refresh", platform.slug()),
            Self::CloudflareTunnel => f.write_str("cloudflare-tunnel"),
            Self::RemotePassword => f.write_str("remote-password"),
            Self::McpToken => f.write_str("mcp-token"),
        }
    }
}
