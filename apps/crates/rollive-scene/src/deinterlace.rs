use serde::{Deserialize, Serialize};

use crate::deinterlace_mode::DeinterlaceMode;
use crate::field_order::FieldOrder;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Deinterlace {
    pub mode: DeinterlaceMode,
    pub field_order: FieldOrder,
}
