use schemars::JsonSchema;
use serde::Deserialize;

/// Arguments of an operation that takes none; agents send `{}`.
#[derive(Debug, Default, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct NoArgs {}
