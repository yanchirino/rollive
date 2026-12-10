use serde::{Deserialize, Serialize};

use crate::projection::Projection;
use crate::region_rule::RegionRule;
use crate::youtube_latency::YoutubeLatency;

/// How YouTube runs the broadcasts of a setup; fixed when the broadcast is created.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each flag is an independent YouTube setting"
)]
pub struct YoutubeOptions {
    pub latency: YoutubeLatency,
    pub dvr: bool,
    pub embed: bool,
    pub record_from_start: bool,
    pub projection: Projection,
    pub region_rule: RegionRule,
    /// ISO 3166-1 alpha-2 codes; empty leaves every region free.
    pub regions: Vec<String>,
    /// Holds the broadcast in testing so it can be checked before going public.
    pub preview: bool,
    /// Only applies to previews; YouTube refuses a nonzero delay with low latencies.
    pub delay_seconds: u32,
    /// Image file sent as the broadcast's thumbnail.
    pub thumbnail: Option<String>,
}

impl Default for YoutubeOptions {
    fn default() -> Self {
        Self {
            latency: YoutubeLatency::default(),
            dvr: true,
            embed: true,
            record_from_start: true,
            projection: Projection::default(),
            region_rule: RegionRule::default(),
            regions: Vec::new(),
            preview: false,
            delay_seconds: 0,
            thumbnail: None,
        }
    }
}
