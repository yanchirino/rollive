use std::sync::{Arc, mpsc};
use std::thread;

use rollive_setup::RemoteSettings;
use tauri::{AppHandle, Listener, Manager};

use super::action::run_action;
use super::hub::RemoteHub;
use super::state::remote_state;
use crate::ext::{ExtHub, events_between};
use crate::keychain::{Keychain, SecretName};
use crate::recording::RecordingHandle;
use crate::setups::SetupFeed;
use crate::shared::AppEvent;
use crate::streaming::StreamingHandle;

/// The studio as remote panels and page scripts see it now.
pub fn current(app: &AppHandle) -> rollive_remote::RemoteState {
    let setup = app.state::<SetupFeed>().setup();
    remote_state(
        setup.as_deref(),
        app.state::<RecordingHandle>().is_active(),
        app.state::<StreamingHandle>().is_active(),
    )
}

/// (Re)starts the server from the saved settings and keychain password.
pub fn configure(app: &AppHandle, settings: RemoteSettings) {
    let password = Keychain.secret(SecretName::RemotePassword);
    let actions = app.clone();
    let reader = app.clone();
    let result = app.state::<RemoteHub>().apply(
        settings,
        &password,
        Arc::new(move |action| run_action(&actions, action)),
        Arc::new(move || current(&reader)),
    );
    if let Err(error) = result {
        tracing::error!(%error, port = settings.port, "remote control server failed to start");
    }
}

/// Pushes state changes made anywhere in the app to remote panels and to scripts.
pub fn watch(app: AppHandle) {
    let (notify, changes) = mpsc::channel();
    app.state::<SetupFeed>().subscribe(notify.clone());
    for event in [AppEvent::RecordingStatus, AppEvent::StreamingStatus] {
        let notify = notify.clone();
        app.listen(event.name(), move |_| {
            let _ = notify.send(());
        });
    }
    thread::spawn(move || {
        let mut last: Option<rollive_remote::RemoteState> = None;
        loop {
            let state = current(&app);
            if last.as_ref() != Some(&state) {
                if let Some(old) = &last {
                    app.state::<ExtHub>().dispatch(&events_between(old, &state));
                }
                app.state::<RemoteHub>().publish(state.clone());
                last = Some(state);
            }
            if changes.recv().is_err() {
                return;
            }
            changes.try_iter().for_each(drop);
        }
    });
}
