use super::super::media_hub::MediaHub;
use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use rollive_scene::SourceId;
use rollive_setup::SourceHotkey;
use schemars::JsonSchema;
use serde::Deserialize;
use std::time::Instant;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct MediaHotkeyArgs {
    pub source: SourceId,
    pub action: SourceHotkey,
}

#[derive(Debug)]
pub struct MediaHotkey;

impl Operation<AppHandle> for MediaHotkey {
    const NAME: &'static str = "media_hotkey";
    const DESCRIPTION: &'static str = "Runs a media source hotkey action.";
    type Args = MediaHotkeyArgs;
    type Output = ();

    fn run(app: &AppHandle, args: MediaHotkeyArgs) -> std::result::Result<(), OperationError> {
        perform(app.clone(), args.source, args.action);
        Ok(())
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, source: SourceId, action: SourceHotkey) {
    let media = app.state::<MediaHub>();
    media.hotkey(source, action, Instant::now());
}
