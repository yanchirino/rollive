use rollive_setup::{Setup, SetupKind, preferred_encoder};
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

use crate::catalog::{Operation, OperationError};
use crate::encoding::video_encoders;
use crate::preview::PreviewHandle;
use crate::setups::ServiceError;
use crate::setups::support::{SetupState, refresh_stingers};
use crate::shared::lock;
use crate::streaming::StreamingHandle;

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct CreateSetupArgs {
    pub name: String,
    pub kind: SetupKind,
    pub first_scene: String,
}

#[derive(Debug)]
pub struct CreateSetup;

impl Operation<AppHandle> for CreateSetup {
    const NAME: &'static str = "create_setup";
    const DESCRIPTION: &'static str =
        "Creates a setup with one empty scene and opens it, using the best video encoder found.";
    type Args = CreateSetupArgs;
    type Output = Setup;

    fn run(app: &AppHandle, args: CreateSetupArgs) -> Result<Setup, OperationError> {
        let encoder = preferred_encoder(&video_encoders());
        let setup = {
            let state = app.state::<SetupState>();
            let mut service = lock(&state);
            if app.state::<StreamingHandle>().streams_vertical() {
                return Err(ServiceError::VerticalStreaming.into());
            }
            service.create(&args.name, args.kind, &args.first_scene)?;
            service.configure(|setup| {
                setup.stream.encoder = setup.stream.encoder.switched_to(encoder);
                setup.recording.encoder = setup.recording.encoder.switched_to(encoder);
            })?
        };
        crate::projector::reopen(app);
        refresh_stingers(app, &app.state::<PreviewHandle>(), &setup);
        Ok(setup)
    }
}
