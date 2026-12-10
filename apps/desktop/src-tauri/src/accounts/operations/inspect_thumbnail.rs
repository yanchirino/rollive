#[allow(unused_imports)]
use crate::catalog::{Operation, OperationError};
use rollive_broadcast::Thumbnail;
use schemars::JsonSchema;
use serde::Deserialize;
use std::path::Path;
use tauri::AppHandle;

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct InspectThumbnailArgs {
    pub path: String,
}

#[derive(Debug)]
pub struct InspectThumbnail;

impl Operation<AppHandle> for InspectThumbnail {
    const NAME: &'static str = "inspect_thumbnail";
    const DESCRIPTION: &'static str = "Reads an image's size and weight and checks them against YouTube's thumbnail limits: JPEG or PNG, at most 2 MB, at least 640x360, 16:9.";
    type Args = InspectThumbnailArgs;
    type Output = Thumbnail;

    fn run(_: &AppHandle, args: InspectThumbnailArgs) -> Result<Thumbnail, OperationError> {
        Ok(Thumbnail::check(Path::new(&args.path)))
    }
}
