use serde::{Deserialize, Serialize};

/// How the scenes' sound follows a stinger.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum AudioFadeStyle {
    /// The leaving scene fades out up to the transition point and the incoming one fades in
    /// after it.
    #[default]
    FadeOutFadeIn,
    /// Both cross over the whole stinger.
    CrossFade,
}
