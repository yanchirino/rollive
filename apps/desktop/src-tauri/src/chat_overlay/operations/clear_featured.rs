use tauri::{AppHandle, Manager};

use crate::catalog::{NoArgs, Operation, OperationError};
use crate::chat_overlay::{FeaturedQueueState, featured_changed};
use crate::shared::lock;

#[derive(Debug)]
pub struct ClearFeatured;

impl Operation<AppHandle> for ClearFeatured {
    const NAME: &'static str = "clear_featured";
    const DESCRIPTION: &'static str =
        "Takes the featured chat message off screen and empties the queue.";
    type Args = NoArgs;
    type Output = ();

    fn run(app: &AppHandle, _: NoArgs) -> Result<(), OperationError> {
        if lock(&app.state::<FeaturedQueueState>()).clear() {
            featured_changed(app);
        }
        Ok(())
    }
}
