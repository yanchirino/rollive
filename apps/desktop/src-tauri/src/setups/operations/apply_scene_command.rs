use super::super::error::{Result, ServiceError};
use crate::catalog::{Operation, OperationError};
use crate::preview::PreviewHandle;
use crate::setups::support::{SetupState, vertical_locked};
use crate::shared::lock;
use rollive_scene::SceneCommand;
use rollive_setup::Setup;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ApplySceneCommandArgs {
    pub command: SceneCommand,
}

#[derive(Debug)]
pub struct ApplySceneCommand;

impl Operation<AppHandle> for ApplySceneCommand {
    const NAME: &'static str = "apply_scene_command";
    const DESCRIPTION: &'static str =
        "Edits the open setup's scenes, sources, groups and filters; the change can be undone.";
    type Args = ApplySceneCommandArgs;
    type Output = Setup;

    fn run(
        app: &AppHandle,
        args: ApplySceneCommandArgs,
    ) -> std::result::Result<Setup, OperationError> {
        perform(app.clone(), args.command).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, command: SceneCommand) -> Result<Setup> {
    let state = app.state::<SetupState>();
    let preview = app.state::<PreviewHandle>();
    let locked = match command {
        SceneCommand::CreateVertical { .. } => vertical_locked(&app, false),
        SceneCommand::RemoveVertical => vertical_locked(&app, true),
        _ => false,
    };
    if locked {
        return Err(ServiceError::VerticalOnAir);
    }
    tracing::debug!(?command, "scene command");
    lock(&state).apply_during(command, preview.transition().transitioning())
}
