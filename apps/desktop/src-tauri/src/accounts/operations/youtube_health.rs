use super::super::broadcast_state::BroadcastState;
use super::super::platform_api::with_api;
#[allow(unused_imports)]
use crate::catalog::{NoArgs, Operation, OperationError};
use crate::shared::lock;
use rollive_broadcast::BroadcastHealth;
use rollive_setup::Platform;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct YoutubeHealth;

impl Operation<AppHandle> for YoutubeHealth {
    const NAME: &'static str = "youtube_health";
    const DESCRIPTION: &'static str = "Viewers and stream health of the running YouTube broadcast, or nothing when there is none. Costs two quota units, so callers poll it every 30 seconds at most.";
    type Args = NoArgs;
    type Output = Option<BroadcastHealth>;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<Self::Output, OperationError> {
        let Some(broadcast) = lock(&app.state::<BroadcastState>()).clone() else {
            return Ok(None);
        };
        with_api(Platform::Youtube, |api| api.health(&broadcast))
            .map(Some)
            .map_err(OperationError::failed)
    }
}
