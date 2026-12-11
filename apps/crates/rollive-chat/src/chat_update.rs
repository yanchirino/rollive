use rollive_setup::Platform;
use serde::{Deserialize, Serialize};

use crate::chat_message::ChatMessage;
use crate::chat_reach::ChatReach;

/// Something that changes the chat panel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ChatUpdate {
    Message(ChatMessage),
    Deleted {
        platform: Platform,
        id: String,
    },
    /// A user's messages were removed (timeout or ban).
    Cleared {
        platform: Platform,
        author: String,
    },
    /// Only members can write while `on`.
    MembersOnly {
        platform: Platform,
        on: bool,
    },
    Reach {
        platform: Platform,
        reach: ChatReach,
    },
}
