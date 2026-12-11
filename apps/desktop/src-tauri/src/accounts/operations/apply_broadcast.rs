use super::super::broadcast_failure::BroadcastFailure;
use super::super::broadcast_state::BroadcastState;
use super::super::credentials::has_account;
use super::super::failure_reason::FailureReason;
use super::super::platform_api::with_api;
#[allow(unused_imports)]
use crate::catalog::{NoArgs, Operation, OperationError};
use crate::setups::support::SetupState;
use crate::shared::lock;
use rollive_broadcast::BroadcastError;
use rollive_setup::Platform;
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Manager};

const GO_LIVE_ATTEMPTS: u32 = 20;
const GO_LIVE_RETRY: Duration = Duration::from_secs(3);

#[derive(Debug)]
pub struct ApplyBroadcast;

impl Operation<AppHandle> for ApplyBroadcast {
    const NAME: &'static str = "apply_broadcast";
    const DESCRIPTION: &'static str = "Sends the setup's title and categories to every streamed account; the platforms that failed come back so their rows can warn. The first call of a stream creates its YouTube broadcast.";
    type Args = NoArgs;
    type Output = Vec<BroadcastFailure>;

    fn run(
        app: &AppHandle,
        _: NoArgs,
    ) -> std::result::Result<Vec<BroadcastFailure>, OperationError> {
        Ok(perform(app.clone()))
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) -> Vec<BroadcastFailure> {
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
            _ => api.start(&info.title, category, info.privacy, &info.youtube),
        });
        match result {
            Ok(Some(id)) => {
                go_live(id.clone(), info.youtube.preview);
                *youtube = Some(id);
            }
            Ok(None) => {}
            Err(error) => {
                tracing::warn!(?platform, %error, "broadcast info not applied");
                let reason = match error {
                    BroadcastError::QuotaExceeded => FailureReason::QuotaExceeded,
                    _ => FailureReason::Refused,
                };
                failed.push(BroadcastFailure { platform, reason });
            }
        }
    }
    failed
}

/// YouTube only takes a broadcast live, or to testing for a preview, once it sees the stream,
/// which can take a few seconds after binding; the attempts run apart so applying the title
/// does not wait for them.
fn go_live(broadcast: String, preview: bool) {
    thread::spawn(move || {
        for _ in 0..GO_LIVE_ATTEMPTS {
            let moved = with_api(Platform::Youtube, |api| {
                if preview {
                    api.preview(&broadcast)
                } else {
                    api.go_live(&broadcast)
                }
            });
            if moved.is_ok() {
                return;
            }
            thread::sleep(GO_LIVE_RETRY);
        }
        tracing::warn!(%broadcast, "the YouTube broadcast did not go live");
    });
}
