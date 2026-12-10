use super::super::broadcast_state::BroadcastState;
use super::super::credentials::has_account;
use super::super::platform_api::with_api;
use super::super::thumbnail_outcome::ThumbnailOutcome;
#[allow(unused_imports)]
use crate::catalog::{NoArgs, Operation, OperationError};
use crate::setups::support::SetupState;
use crate::shared::lock;
use rollive_broadcast::BroadcastError;
use rollive_setup::Platform;
use std::path::Path;
use tauri::{AppHandle, Manager};

const FORBIDDEN: u16 = 403;

#[derive(Debug)]
pub struct SendThumbnail;

impl Operation<AppHandle> for SendThumbnail {
    const NAME: &'static str = "send_thumbnail";
    const DESCRIPTION: &'static str = "Uploads the setup's YouTube thumbnail to the running broadcast. Skipped without a thumbnail or a broadcast; refused when the channel is not verified for custom thumbnails.";
    type Args = NoArgs;
    type Output = ThumbnailOutcome;

    fn run(app: &AppHandle, _: NoArgs) -> Result<ThumbnailOutcome, OperationError> {
        let thumbnail = lock(&app.state::<SetupState>())
            .active()
            .and_then(|setup| setup.broadcast.youtube.thumbnail.clone());
        let broadcast = lock(&app.state::<BroadcastState>()).clone();
        let (Some(path), Some(broadcast), true) =
            (thumbnail, broadcast, has_account(Platform::Youtube))
        else {
            return Ok(ThumbnailOutcome::Skipped);
        };
        let sent = with_api(Platform::Youtube, |api| {
            api.set_thumbnail(&broadcast, Path::new(&path))
        });
        Ok(match sent {
            Ok(()) => ThumbnailOutcome::Sent,
            Err(BroadcastError::Thumbnail(_)) => ThumbnailOutcome::Invalid,
            Err(BroadcastError::Refused {
                status: FORBIDDEN, ..
            }) => ThumbnailOutcome::Refused,
            Err(error) => {
                tracing::warn!(%error, "thumbnail not sent");
                ThumbnailOutcome::Failed
            }
        })
    }
}
