use serde::{Deserialize, Serialize};

/// One guest chat message; `author` is `None` when the studio wrote it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ChatLine {
    pub author: Option<String>,
    pub text: String,
}
