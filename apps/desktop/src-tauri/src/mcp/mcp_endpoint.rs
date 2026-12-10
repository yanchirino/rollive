use serde::{Deserialize, Serialize};

/// Where the agent server listens and the token it expects.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpEndpoint {
    pub url: String,
    pub token: String,
}
