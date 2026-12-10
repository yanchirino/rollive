use serde::{Deserialize, Serialize};

/// ProRes flavour, from lightest to heaviest.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum ProResVariant {
    Proxy,
    Lt,
    #[default]
    Standard,
    Hq,
    P4444,
    P4444Xq,
}
