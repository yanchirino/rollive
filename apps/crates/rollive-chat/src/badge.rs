use serde::{Deserialize, Serialize};

use crate::badge_role::BadgeRole;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Badge {
    pub role: BadgeRole,
    /// The platform's own name for the badge, shown as its tooltip.
    pub label: String,
    /// Official badge image when the platform publishes one.
    pub image: Option<String>,
}
