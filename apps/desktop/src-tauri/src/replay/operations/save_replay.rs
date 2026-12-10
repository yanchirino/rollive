use super::super::handle::ReplayHandle;
use super::super::replay_name::replay_name;
use crate::catalog::{NoArgs, Operation, OperationError};
use crate::recording::{Naming, active_recordings_dir};
#[allow(unused_imports)]
use crate::replay::support::*;
use crate::setups::support::SetupState;
use crate::shared::lock;
use chrono::Local;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct SaveReplay;

impl Operation<AppHandle> for SaveReplay {
    const NAME: &'static str = "save_replay";
    const DESCRIPTION: &'static str = "Saves the last seconds held by the replay buffer to a file.";
    type Args = NoArgs;
    type Output = String;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<String, OperationError> {
        perform(app.clone()).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) -> Result<String, String> {
    let setups = app.state::<SetupState>();
    let replay = app.state::<ReplayHandle>();
    let (setup, dir) = {
        let service = lock(&setups);
        let setup = service.require_active().map_err(|e| e.to_string())?;
        let dir = active_recordings_dir(&app, &service).map_err(|e| e.to_string())?;
        (setup, dir)
    };
    let recording = &setup.recording;
    let name = replay_name(
        &recording.replay.prefix,
        &Naming::of(&setup).at(&Local::now()),
        &recording.replay.suffix,
        recording.allow_spaces,
    );
    let path = replay.save(&dir, &name, recording.container, recording.allow_spaces)?;
    tracing::info!(path = %path.display(), "replay saved");
    Ok(path.to_string_lossy().into_owned())
}
