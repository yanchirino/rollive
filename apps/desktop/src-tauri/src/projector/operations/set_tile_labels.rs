use super::super::projector_hub::ProjectorHub;
use super::super::tile_labels::TileLabels;
use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use crate::projector::commands::*;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SetTileLabelsArgs {
    pub labels: TileLabels,
}

#[derive(Debug)]
pub struct SetTileLabels;

impl Operation<AppHandle> for SetTileLabels {
    const NAME: &'static str = "set_tile_labels";
    const DESCRIPTION: &'static str = "Shows or hides the scene names on multiview tiles.";
    type Args = SetTileLabelsArgs;
    type Output = ();

    fn run(app: &AppHandle, args: SetTileLabelsArgs) -> std::result::Result<(), OperationError> {
        perform(app.clone(), args.labels);
        Ok(())
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, labels: TileLabels) {
    let hub = app.state::<ProjectorHub>();
    hub.set_tile_labels(labels);
}
