use super::super::broadcast_state::BroadcastState;
use super::super::credentials::has_account;
use super::super::platform_api::with_api;
#[allow(unused_imports)]
use crate::catalog::{NoArgs, Operation, OperationError};
use crate::setups::support::SetupState;
use crate::shared::lock;
use rollive_setup::Platform;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct ApplyBroadcast;

impl Operation<AppHandle> for ApplyBroadcast {
    const NAME: &'static str = "apply_broadcast";
    const DESCRIPTION: &'static str = "Sends the setup's title and categories to every streamed account; the platforms that failed come back so their rows can warn. The first call of a stream creates its YouTube broadcast.";
    type Args = NoArgs;
    type Output = Vec<Platform>;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<Vec<Platform>, OperationError> {
        Ok(perform(app.clone()))
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) -> Vec<Platform> {
    let setups = app.state::<SetupState>();
    let broadcast = app.state::<BroadcastState>();
    let (info, streamed) = {
        let service = lock(&setups);
        let info = service
            .active()
            .map_or_else(Default::default, |s| s.broadcast.clone());
        (info, service.streamed())
    };
    let mut youtube = lock(&broadcast);
    let mut failed = Vec::new();
    for platform in streamed.iter().map(|d| d.platform) {
        if !has_account(platform) {
            continue;
        }
        let category = info.category(platform).map(|c| c.id.as_str());
        let result = with_api(platform, |api| match youtube.as_deref() {
            Some(id) if platform == Platform::Youtube => {
                api.update(Some(id), &info.title, category).map(|()| None)
            }
            _ => api.start(&info.title, category, info.privacy),
        });
        match result {
            Ok(Some(id)) => *youtube = Some(id),
            Ok(None) => {}
            Err(error) => {
                tracing::warn!(?platform, %error, "broadcast info not applied");
                failed.push(platform);
            }
        }
    }
    failed
}
