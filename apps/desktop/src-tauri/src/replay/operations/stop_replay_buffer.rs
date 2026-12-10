use super::super::handle::ReplayHandle;
use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use crate::replay::support::*;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct StopReplayBuffer;

impl Operation<AppHandle> for StopReplayBuffer {
    const NAME: &'static str = "stop_replay_buffer";
    const DESCRIPTION: &'static str =
        "Stops the replay buffer, dropping what it held, until it is started again.";
    type Args = NoArgs;
    type Output = ();

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<(), OperationError> {
        perform(app.clone());
        Ok(())
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) {
    let replay = app.state::<ReplayHandle>();
    replay.stop();
}
