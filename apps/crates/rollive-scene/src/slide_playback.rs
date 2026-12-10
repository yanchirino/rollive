use serde::{Deserialize, Serialize};

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum SlidePlayback {
    /// Stops on the last slide.
    Once,
    #[default]
    Loop,
    /// Picks any slide but the current one each time.
    Random,
}
