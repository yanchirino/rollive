use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum BadgeRole {
    Owner,
    Moderator,
    Vip,
    /// Channel member or subscriber.
    Member,
    Verified,
    Other,
}
