use schemars::JsonSchema;
use serde::Deserialize;

/// Arguments of the operations that act on one setup by name.
#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct SetupName {
    pub name: String,
}
