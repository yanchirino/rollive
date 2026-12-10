use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use crate::preview::commands::*;
use crate::setups::support::SetupState;
use crate::shared::lock;
use rollive_scene::FilterType;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct AvailableFilters;

impl Operation<AppHandle> for AvailableFilters {
    const NAME: &'static str = "available_filters";
    const DESCRIPTION: &'static str =
        "Filters the \"add filter\" menu offers on this machine and the active setup's canvas.";
    type Args = NoArgs;
    type Output = Vec<FilterType>;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<Vec<FilterType>, OperationError> {
        Ok(perform(app.clone()))
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) -> Vec<FilterType> {
    let setups = app.state::<SetupState>();
    let wide = lock(&setups)
        .active()
        .is_some_and(|s| s.video.color.wide_canvas());
    FilterType::offered(rollive_render::nvidia_video_available(), wide)
}
