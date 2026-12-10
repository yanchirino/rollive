use super::super::recommendation::Recommendation;
use super::super::run::run;
use super::super::wizard_request::WizardRequest;
use crate::catalog::{Operation, OperationError};
use crate::keychain::Keychain;
use crate::setups::support::SetupState;
use crate::shared::lock;
#[allow(unused_imports)]
use crate::wizard::support::TEST_DURATION;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct RunWizardArgs {
    pub request: WizardRequest,
}

#[derive(Debug)]
pub struct RunWizard;

impl Operation<AppHandle> for RunWizard {
    const NAME: &'static str = "run_wizard";
    const DESCRIPTION: &'static str =
        "Tests this machine and connection and recommends video and encoding settings.";
    type Args = RunWizardArgs;
    type Output = Recommendation;

    fn run(
        app: &AppHandle,
        args: RunWizardArgs,
    ) -> std::result::Result<Recommendation, OperationError> {
        tauri::async_runtime::block_on(perform(app.clone(), args.request))
            .map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
async fn perform(app: AppHandle, request: WizardRequest) -> Result<Recommendation, String> {
    let (setup, streamed) = {
        let state = app.state::<SetupState>();
        let service = lock(&state);
        let setup = service.require_active().map_err(|e| e.to_string())?;
        (setup, service.streamed())
    };
    tauri::async_runtime::spawn_blocking(move || {
        run(
            &setup,
            &streamed,
            request,
            |id| Keychain.key(id),
            TEST_DURATION,
        )
        .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}
