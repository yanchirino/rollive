use serde::{Deserialize, Serialize};

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum SlideTransition {
    Cut,
    #[default]
    Fade,
    /// The next slide moves in over the current one.
    Swipe,
    /// The next slide pushes the current one out.
    Slide,
}
