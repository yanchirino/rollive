use std::time::Instant;

use tauri::{AppHandle, Manager};

use crate::catalog::{NoArgs, Operation, OperationError};
use crate::chat_overlay::{FeaturedQueueState, featured_changed};
use crate::shared::lock;

#[derive(Debug)]
pub struct SkipFeatured;

impl Operation<AppHandle> for SkipFeatured {
    const NAME: &'static str = "skip_featured";
    const DESCRIPTION: &'static str = "Shows the next featured chat message in the queue.";
    type Args = NoArgs;
    type Output = ();

    fn run(app: &AppHandle, _: NoArgs) -> Result<(), OperationError> {
        if lock(&app.state::<FeaturedQueueState>()).skip(Instant::now()) {
            featured_changed(app);
        }
        Ok(())
    }
}
