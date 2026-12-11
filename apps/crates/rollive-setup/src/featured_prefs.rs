use serde::{Deserialize, Serialize};

/// How long a featured chat message stays on screen before the next one takes its place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct FeaturedPrefs {
    /// Within `FEATURED_SECONDS_RANGE`.
    pub seconds: u32,
    /// Keeps each message until it is taken down by hand.
    pub until_removed: bool,
}

pub const FEATURED_SECONDS_RANGE: std::ops::RangeInclusive<u32> = 1..=600;

impl FeaturedPrefs {
    /// How long each message shows, `None` while it stays until taken down.
    pub fn duration(self) -> Option<std::time::Duration> {
        (!self.until_removed).then(|| {
            let seconds = self.seconds.clamp(
                *FEATURED_SECONDS_RANGE.start(),
                *FEATURED_SECONDS_RANGE.end(),
            );
            std::time::Duration::from_secs(u64::from(seconds))
        })
    }
}

impl Default for FeaturedPrefs {
    fn default() -> Self {
        Self {
            seconds: 10,
            until_removed: false,
        }
    }
}
