use std::time::Duration;

use rollive_output::EncoderPool;
use rollive_setup::{Destination, Setup};
use tauri::{AppHandle, Manager};

use super::handle::StreamingHandle;
use super::link_options::link_options;
use super::stream_output::stream_outputs;
use crate::keychain::Keychain;

pub(crate) const NO_DESTINATIONS: &str = "no enabled destinations";
pub(crate) const PUBLISH_INTERVAL: Duration = Duration::from_secs(1);

/// While live, opens and closes links until they match the setup's destinations.
pub(crate) fn sync_live(
    app: &AppHandle,
    setup: &Setup,
    streamed: &[Destination],
) -> Result<(), String> {
    let streaming = app.state::<StreamingHandle>();
    if !streaming.is_active() {
        return Ok(());
    }
    streaming
        .sync(
            &app.state::<EncoderPool>(),
            &stream_outputs(setup, streamed, |id| Keychain.key(id)),
            link_options(&setup.stream),
        )
        .map_err(|e| e.to_string())
}
