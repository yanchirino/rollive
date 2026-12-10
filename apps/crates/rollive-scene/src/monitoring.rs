use serde::{Deserialize, Serialize};

/// Where a source is heard: the program output, the operator's monitor device, or both.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Monitoring {
    #[default]
    Off,
    MonitorOnly,
    MonitorAndOutput,
}

impl Monitoring {
    pub fn monitored(self) -> bool {
        self != Self::Off
    }

    pub fn in_output(self) -> bool {
        self != Self::MonitorOnly
    }
}
