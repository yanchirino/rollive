use serde::{Deserialize, Serialize};

use super::property_control::PropertyControl;

/// One setting shown as a generic field; `label` is written by the extension author.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PropertySpec {
    pub key: String,
    pub label: String,
    pub control: PropertyControl,
}
