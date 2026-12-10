use serde::{Deserialize, Serialize};

use crate::meter_decay::MeterDecay;
use crate::peak_meter::PeakMeter;

/// Mixing and metering choices edited in the audio settings.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct AudioOptions {
    /// Mix with a fixed, minimal buffer instead of growing it to wait for late sources.
    pub low_latency: bool,
    pub peak_meter: PeakMeter,
    pub meter_decay: MeterDecay,
}
