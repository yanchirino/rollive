use serde::{Deserialize, Serialize};

/// How the chat and featured-message sources draw each line.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum OverlayStyle {
    /// Every line on one shared translucent background.
    #[default]
    Panel,
    /// A bar with an accent edge, author and message side by side.
    Banner,
    /// Bare text with a shadow, no background.
    Minimal,
}
