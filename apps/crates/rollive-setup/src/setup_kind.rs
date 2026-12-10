use serde::{Deserialize, Serialize};

/// What the setup is for; decides which Studio panels apply (chat and destinations only stream).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum SetupKind {
    #[default]
    Stream,
    Record,
    Call,
}
