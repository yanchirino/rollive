use super::super::broadcast_state::BroadcastState;
use super::super::credentials::has_account;
use super::super::platform_api::with_api;
use super::super::platform_live::PlatformLive;
#[allow(unused_imports)]
use crate::catalog::{NoArgs, Operation, OperationError};
use crate::setups::support::SetupState;
use crate::shared::lock;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct LiveStatusCheck;

impl Operation<AppHandle> for LiveStatusCheck {
    const NAME: &'static str = "live_status";
    const DESCRIPTION: &'static str = "Asks every streamed platform the account is signed in to whether the stream is really on air, with its viewers and, on YouTube, the broadcast stage and stream health. Platforms that cannot be reached are left out. Costs about three YouTube quota units, so callers poll every 30 seconds at most.";
    type Args = NoArgs;
    type Output = Vec<PlatformLive>;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<Self::Output, OperationError> {
        let streamed = lock(&app.state::<SetupState>()).streamed();
        let broadcast = lock(&app.state::<BroadcastState>()).clone();
        Ok(streamed
            .iter()
            .map(|d| d.platform)
            .filter(|&platform| has_account(platform))
            .filter_map(|platform| {
                with_api(platform, |api| api.live(broadcast.as_deref()))
                    .inspect_err(|error| tracing::debug!(?platform, %error, "live status"))
                    .ok()
                    .map(|status| PlatformLive { platform, status })
            })
            .collect())
    }
}
