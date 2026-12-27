use super::super::default_geometry::default_geometry;
use super::super::error::Result;
use super::super::windows;
use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use crate::projector::commands::*;
use crate::setups::support::SetupState;
use crate::shared::lock;
use rollive_setup::{MonitorId, Projector, ProjectorKind, ProjectorPlacement, WindowGeometry};
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct OpenProjectorArgs {
    pub kind: ProjectorKind,
    pub monitor: Option<MonitorId>,
    pub window: Option<WindowGeometry>,
}

#[derive(Debug)]
pub struct OpenProjector;

impl Operation<AppHandle> for OpenProjector {
    const NAME: &'static str = "open_projector";
    const DESCRIPTION: &'static str = "Opens a projector of `kind`, full screen on `monitor` or in a window without one; returns its window label.";
    type Args = OpenProjectorArgs;
    type Output = String;

    fn run(
        app: &AppHandle,
        args: OpenProjectorArgs,
    ) -> std::result::Result<String, OperationError> {
        tauri::async_runtime::block_on(perform(app.clone(), args.kind, args.monitor, args.window))
            .map_err(OperationError::failed)
    }
}

#[allow(
    clippy::unused_async,
    reason = "async commands run off the main thread, where building a window can deadlock"
)]
#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
async fn perform(
    app: AppHandle,
    kind: ProjectorKind,
    monitor: Option<MonitorId>,
    window: Option<WindowGeometry>,
) -> Result<String> {
    let placement = match (monitor, window) {
        (Some(monitor), _) => ProjectorPlacement::Monitor(monitor),
        (None, Some(geometry)) => ProjectorPlacement::Window(geometry),
        (None, None) => {
            let setups = app.state::<SetupState>();
            let setups = lock(&setups);
            ProjectorPlacement::Window(default_geometry(setups.active(), kind))
        }
    };
    windows::open(&app, &Projector { kind, placement })
}
