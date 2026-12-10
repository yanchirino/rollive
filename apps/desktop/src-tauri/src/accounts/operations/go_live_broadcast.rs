use super::super::broadcast_state::BroadcastState;
use super::super::platform_api::with_api;
#[allow(unused_imports)]
use crate::catalog::{NoArgs, Operation, OperationError};
use crate::shared::lock;
use rollive_broadcast::BroadcastError;
use rollive_setup::Platform;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct GoLiveBroadcast;

impl Operation<AppHandle> for GoLiveBroadcast {
    const NAME: &'static str = "go_live_broadcast";
    const DESCRIPTION: &'static str =
        "Takes the YouTube broadcast held in preview to live, making it public to its audience.";
    type Args = NoArgs;
    type Output = ();

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<(), OperationError> {
        let broadcast = lock(&app.state::<BroadcastState>())
            .clone()
            .ok_or(BroadcastError::Missing("broadcast"))
            .map_err(OperationError::failed)?;
        with_api(Platform::Youtube, |api| api.go_live(&broadcast)).map_err(OperationError::failed)
    }
}
