use serde::{Deserialize, Serialize};

use crate::filter_id::FilterId;
use crate::filter_kind::FilterKind;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Filter {
    pub id: FilterId,
    pub enabled: bool,
    pub kind: FilterKind,
}

impl Filter {
    /// An enabled filter under a new id.
    pub fn new(kind: FilterKind) -> Self {
        Self {
            id: FilterId::new(),
            enabled: true,
            kind,
        }
    }
}
