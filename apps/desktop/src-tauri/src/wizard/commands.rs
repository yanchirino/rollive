#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri deserializes command arguments by value"
)]

use std::time::Duration;

use rollive_setup::{Setup, preferred_encoder};
use tauri::{AppHandle, Manager, State};

use super::apply::apply;
use super::recommendation::Recommendation;
use super::run::run;
use super::wizard_request::WizardRequest;
use crate::encoding::commands::video_encoders;
use crate::keychain::Keychain;
use crate::setups::ServiceError;
use crate::setups::commands::SetupState;
use crate::shared::lock;

const TEST_DURATION: Duration = Duration::from_secs(5);

#[tauri::command]
pub async fn run_wizard(app: AppHandle, request: WizardRequest) -> Result<Recommendation, String> {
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

#[tauri::command]
pub fn apply_recommendation(
    state: State<'_, SetupState>,
    recommendation: Recommendation,
) -> Result<Setup, ServiceError> {
    let preferred = preferred_encoder(&video_encoders());
    lock(&state).configure(|setup| apply(setup, &recommendation, preferred))
}
