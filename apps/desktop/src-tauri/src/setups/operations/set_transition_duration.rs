use super::super::error::Result;
use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use crate::setups::support::SetupState;
use crate::shared::lock;
use rollive_setup::Setup;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SetTransitionDurationArgs {
    pub ms: u32,
}

#[derive(Debug)]
pub struct SetTransitionDuration;

impl Operation<AppHandle> for SetTransitionDuration {
    const NAME: &'static str = "set_transition_duration";
    const DESCRIPTION: &'static str = "The current transition's duration, within 50–20000 ms.";
    type Args = SetTransitionDurationArgs;
    type Output = Setup;

    fn run(
        app: &AppHandle,
        args: SetTransitionDurationArgs,
    ) -> std::result::Result<Setup, OperationError> {
        perform(app.clone(), args.ms).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, ms: u32) -> Result<Setup> {
    let state = app.state::<SetupState>();
    lock(&state).try_configure(|setup| setup.transitions.set_duration(ms))
}
