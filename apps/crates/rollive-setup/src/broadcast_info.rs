use serde::{Deserialize, Serialize};

use crate::platform::Platform;
use crate::platform_category::PlatformCategory;
use crate::privacy::Privacy;
use crate::youtube_options::YoutubeOptions;

/// What each broadcast of the setup announces; applied to the platforms when it goes live.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct BroadcastInfo {
    pub title: String,
    pub categories: Vec<PlatformCategory>,
    pub privacy: Privacy,
    pub youtube: YoutubeOptions,
}

impl BroadcastInfo {
    pub fn category(&self, platform: Platform) -> Option<&PlatformCategory> {
        self.categories.iter().find(|c| c.platform == platform)
    }
}
