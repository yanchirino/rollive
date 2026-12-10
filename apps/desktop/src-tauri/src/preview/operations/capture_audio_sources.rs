use super::super::preview_handle::PreviewHandle;
use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use crate::preview::commands::*;
use rollive_scene::SourceId;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct CaptureAudioSources;

impl Operation<AppHandle> for CaptureAudioSources {
    const NAME: &'static str = "capture_audio_sources";
    const DESCRIPTION: &'static str = "Sources whose capture carries sound.";
    type Args = NoArgs;
    type Output = Vec<SourceId>;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<Vec<SourceId>, OperationError> {
        Ok(perform(app.clone()))
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) -> Vec<SourceId> {
    let preview = app.state::<PreviewHandle>();
    preview.capture_audio_sources()
}
