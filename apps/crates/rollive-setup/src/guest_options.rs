use serde::{Deserialize, Serialize};

/// What the studio sends to and records from one guest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct GuestOptions {
    pub return_feed: bool,
    /// Off means the guest hears the full program, their own voice included.
    pub mix_minus: bool,
    pub iso: bool,
}

impl Default for GuestOptions {
    fn default() -> Self {
        Self {
            return_feed: true,
            mix_minus: true,
            iso: true,
        }
    }
}
