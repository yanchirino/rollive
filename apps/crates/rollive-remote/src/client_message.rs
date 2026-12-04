use serde::{Deserialize, Serialize};

use crate::remote_action::RemoteAction;

/// The first message must be `hello`; anything else closes the connection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ClientMessage {
    Hello { password: String },
    Request { id: u64, action: RemoteAction },
}
