use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use crate::projector::commands::*;
use rollive_setup::{MultiviewCell, MultiviewLayout, multiview_cells};
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::AppHandle;

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct MultiviewLayoutCellsArgs {
    pub layout: MultiviewLayout,
}

#[derive(Debug)]
pub struct MultiviewLayoutCells;

impl Operation<AppHandle> for MultiviewLayoutCells {
    const NAME: &'static str = "multiview_layout_cells";
    const DESCRIPTION: &'static str =
        "Where each cell of a multiview layout sits, as fractions of the multiview.";
    type Args = MultiviewLayoutCellsArgs;
    type Output = Vec<MultiviewCell>;

    fn run(
        _: &AppHandle,
        args: MultiviewLayoutCellsArgs,
    ) -> std::result::Result<Vec<MultiviewCell>, OperationError> {
        Ok(perform(args.layout))
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(layout: MultiviewLayout) -> Vec<MultiviewCell> {
    multiview_cells(layout)
}
