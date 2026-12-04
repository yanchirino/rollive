use serde::{Deserialize, Serialize};

use crate::remote_state::RemoteState;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ServerMessage {
    Welcome {
        state: RemoteState,
    },
    Denied,
    /// `error` is `None` when the action ran.
    Response {
        id: u64,
        error: Option<String>,
    },
    State {
        state: RemoteState,
    },
}
