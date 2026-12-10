use serde::{Deserialize, Serialize};

/// A source's push-to-talk or push-to-mute: while enabled, its key decides whether it is heard,
/// and the effect lasts `delay_ms` after the key is released so word endings are not cut.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct PushKey {
    pub enabled: bool,
    pub delay_ms: u32,
}
