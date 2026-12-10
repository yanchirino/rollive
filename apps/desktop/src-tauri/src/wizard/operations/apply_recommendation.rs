use super::super::apply::apply;
use super::super::recommendation::Recommendation;
use crate::catalog::{Operation, OperationError};
use crate::encoding::video_encoders;
use crate::setups::ServiceError;
use crate::setups::support::SetupState;
use crate::shared::lock;
#[allow(unused_imports)]
use crate::wizard::support::*;
use rollive_setup::{Setup, preferred_encoder};
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ApplyRecommendationArgs {
    pub recommendation: Recommendation,
}

#[derive(Debug)]
pub struct ApplyRecommendation;

impl Operation<AppHandle> for ApplyRecommendation {
    const NAME: &'static str = "apply_recommendation";
    const DESCRIPTION: &'static str =
        "Applies the settings the wizard recommended to the open setup.";
    type Args = ApplyRecommendationArgs;
    type Output = Setup;

    fn run(
        app: &AppHandle,
        args: ApplyRecommendationArgs,
    ) -> std::result::Result<Setup, OperationError> {
        perform(app.clone(), args.recommendation).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, recommendation: Recommendation) -> Result<Setup, ServiceError> {
    let state = app.state::<SetupState>();
    let preferred = preferred_encoder(&video_encoders());
    lock(&state).configure(|setup| apply(setup, &recommendation, preferred))
}
