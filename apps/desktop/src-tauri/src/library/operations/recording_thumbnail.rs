use super::super::thumbnails::{THUMBNAIL_WIDTH, thumbnail_path};
use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use crate::library::support::THUMBNAILS_DIR;
use rollive_media::Frame;
use rollive_output::thumbnail;
use schemars::JsonSchema;
use serde::Deserialize;
use std::fs;
use std::path::Path;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct RecordingThumbnailArgs {
    pub path: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub modified_ms: i64,
}

#[derive(Debug)]
pub struct RecordingThumbnail;

impl Operation<AppHandle> for RecordingThumbnail {
    const NAME: &'static str = "recording_thumbnail";
    const DESCRIPTION: &'static str =
        "PNG path of the recording's first frame, generated once and cached.";
    type Args = RecordingThumbnailArgs;
    type Output = String;

    fn run(
        app: &AppHandle,
        args: RecordingThumbnailArgs,
    ) -> std::result::Result<String, OperationError> {
        perform(app.clone(), args.path, args.modified_ms).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, path: String, modified_ms: i64) -> Result<String, String> {
    let cache = app
        .path()
        .app_cache_dir()
        .map_err(|e| e.to_string())?
        .join(THUMBNAILS_DIR);
    let target = thumbnail_path(&cache, &path, modified_ms);
    if !target.exists() {
        let (width, height, rgba) =
            thumbnail(Path::new(&path), THUMBNAIL_WIDTH).map_err(|e| e.to_string())?;
        let png = rollive_content::encode_png(&Frame {
            width,
            height,
            rgba,
        })
        .map_err(|e| e.to_string())?;
        fs::create_dir_all(&cache).map_err(|e| e.to_string())?;
        fs::write(&target, png).map_err(|e| e.to_string())?;
    }
    Ok(target.to_string_lossy().into_owned())
}
