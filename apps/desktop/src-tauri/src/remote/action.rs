use rollive_remote::RemoteAction;
use rollive_scene::SceneCommand;
use rollive_setup::Setup;
use tauri::{AppHandle, Emitter, Manager};

use crate::accounts::commands::apply_broadcast;
use crate::preview::PreviewHandle;
use crate::recording::commands::{start_recording, stop_recording};
use crate::setups::commands::SetupState;
use crate::setups::{ServiceError, SetupService};
use crate::shared::{AppEvent, lock};
use crate::streaming::commands::{start_streaming, stop_streaming};

fn edit(
    app: &AppHandle,
    change: impl FnOnce(&mut SetupService) -> Result<Setup, ServiceError>,
) -> Result<(), String> {
    let state = app.state::<SetupState>();
    let setup = change(&mut lock(&state)).map_err(|e| e.to_string())?;
    let _ = app.emit(AppEvent::SetupChanged.name(), &setup);
    Ok(())
}

/// Runs a remote request as if it came from the Studio and tells the webview.
pub fn run_action(app: &AppHandle, action: RemoteAction) -> Result<(), String> {
    tracing::info!(?action, "remote action");
    match action {
        RemoteAction::SetProgram { scene } => {
            edit(app, |s| s.apply(SceneCommand::SetProgram { scene }))
        }
        RemoteAction::SetPreview { scene } => edit(app, |s| {
            s.apply(SceneCommand::SetPreview { scene: Some(scene) })
        }),
        RemoteAction::Transition => edit(app, |s| {
            let scene = s
                .active()
                .and_then(|setup| setup.scenes.preview)
                .ok_or(ServiceError::NoActiveSetup)?;
            let transitioning = app.state::<PreviewHandle>().transition().transitioning();
            s.apply_during(SceneCommand::Take { scene }, transitioning)
        }),
        RemoteAction::SetMuted { source, muted } => edit(app, |s| {
            let mut audio = s
                .active()
                .map_or_else(Default::default, |setup| setup.audio.source(source));
            audio.muted = muted;
            s.set_source_audio(source, audio)
        }),
        RemoteAction::StartRecording => {
            start_recording(app.clone(), app.state(), app.state(), app.state()).map(|_| ())
        }
        RemoteAction::StopRecording => stop_recording(app.clone(), app.state()).map(|_| ()),
        RemoteAction::StartStreaming => {
            start_streaming(
                app.clone(),
                app.state(),
                app.state(),
                app.state(),
                app.state(),
            )?;
            apply_broadcast(app.state(), app.state());
            Ok(())
        }
        RemoteAction::StopStreaming => {
            stop_streaming(app.clone(), app.state());
            Ok(())
        }
    }
}
