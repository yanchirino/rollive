use std::time::Instant;

use tauri::{AppHandle, Manager};

use crate::catalog::{NoArgs, Operation, OperationError};
use crate::chat_overlay::{FeaturedQueueState, FeaturedState};
use crate::setups::support::SetupState;
use crate::shared::lock;

#[derive(Debug)]
pub struct FeaturedStatus;

impl Operation<AppHandle> for FeaturedStatus {
    const NAME: &'static str = "featured_status";
    const DESCRIPTION: &'static str =
        "The featured chat message on screen and those waiting after it.";
    type Args = NoArgs;
    type Output = FeaturedState;

    fn run(app: &AppHandle, _: NoArgs) -> Result<FeaturedState, OperationError> {
        let duration = lock(&app.state::<SetupState>()).prefs().featured.duration();
        Ok(lock(&app.state::<FeaturedQueueState>()).state(Instant::now(), duration))
    }
}
