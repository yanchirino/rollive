use super::super::handle::ReplayHandle;
use super::super::target::replay_target;
use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use crate::replay::support::REPLAY_OFF;
use crate::setups::support::SetupState;
use crate::shared::lock;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct StartReplayBuffer;

impl Operation<AppHandle> for StartReplayBuffer {
    const NAME: &'static str = "start_replay_buffer";
    const DESCRIPTION: &'static str =
        "Lets the replay buffer run again after it was stopped; the setup must have it enabled.";
    type Args = NoArgs;
    type Output = ();

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<(), OperationError> {
        perform(app.clone()).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) -> Result<(), String> {
    let setups = app.state::<SetupState>();
    let replay = app.state::<ReplayHandle>();
    let enabled = lock(&setups)
        .active()
        .is_some_and(|s| replay_target(s).is_some());
    if !enabled {
        return Err(REPLAY_OFF.into());
    }
    replay.start();
    Ok(())
}
