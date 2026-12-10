use serde::{Deserialize, Serialize};

/// How much of the studio a browser source's page may read and drive through its script bridge,
/// from nothing to everything; each level includes the ones before it.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Default,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum PagePermission {
    None,
    /// Whether the studio records or streams.
    #[default]
    ReadStatus,
    /// Also the scenes and which one is on air.
    ReadUser,
    /// Also switching scenes.
    Basic,
    /// Also starting and stopping outputs.
    Advanced,
    Full,
}

impl PagePermission {
    /// The level number pages read back, 0 for `None` up to 5 for `Full`.
    pub fn level(self) -> u8 {
        self as u8
    }
}
