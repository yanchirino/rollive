use std::time::Instant;

use tauri::{AppHandle, Manager};

use super::feature_chat_message::FeaturedMessageArgs;
use crate::catalog::{Operation, OperationError};
use crate::chat_overlay::{FeaturedQueueState, featured_changed};
use crate::shared::lock;

#[derive(Debug)]
pub struct WithdrawFeatured;

impl Operation<AppHandle> for WithdrawFeatured {
    const NAME: &'static str = "withdraw_featured";
    const DESCRIPTION: &'static str =
        "Takes a featured chat message off screen or out of the queue.";
    type Args = FeaturedMessageArgs;
    type Output = ();

    fn run(app: &AppHandle, args: FeaturedMessageArgs) -> Result<(), OperationError> {
        let withdrawn = lock(&app.state::<FeaturedQueueState>()).withdraw(
            args.platform,
            &args.id,
            Instant::now(),
        );
        if withdrawn {
            featured_changed(app);
        }
        Ok(())
    }
}
