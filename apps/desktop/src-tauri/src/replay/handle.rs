use crate::shared::lock;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use rollive_output::EncoderPool;
use rollive_setup::RecordingContainer;

use super::replay_job::ReplayJob;
use super::session::Session;

const NOT_RUNNING: &str = "replay buffer is off";

#[derive(Debug, Default)]
struct State {
    running: Option<(ReplayJob, Session)>,
    /// Stopped by hand: stays off until started again, whatever the setup asks.
    stopped: bool,
}

/// Shared by the render loop (which keeps it in sync with the setup) and the replay commands.
#[derive(Debug, Clone, Default)]
pub struct ReplayHandle(Arc<Mutex<State>>);

impl ReplayHandle {
    /// Starts, restarts or stops the buffer so it matches `wanted`, unless it was stopped by
    /// hand.
    pub fn sync(&self, pool: &EncoderPool, wanted: Option<ReplayJob>) {
        let mut state = lock(&self.0);
        let wanted = wanted.filter(|_| !state.stopped);
        let running = &mut state.running;
        if running.as_ref().map(|(job, _)| job) == wanted.as_ref() {
            return;
        }
        finish(running);
        *running = wanted.and_then(|job| {
            Session::start(pool, &job)
                .inspect_err(|e| tracing::warn!(error = %e, "replay buffer failed to start"))
                .ok()
                .map(|session| (job, session))
        });
    }

    pub fn is_active(&self) -> bool {
        lock(&self.0).running.is_some()
    }

    /// Stops the buffer until [`Self::start`]; what it held is dropped.
    pub fn stop(&self) {
        let mut state = lock(&self.0);
        state.stopped = true;
        finish(&mut state.running);
    }

    /// Lets the buffer run again from the next sync.
    pub fn start(&self) {
        lock(&self.0).stopped = false;
    }

    pub fn save(
        &self,
        dir: &Path,
        name: &str,
        container: RecordingContainer,
        allow_spaces: bool,
    ) -> Result<PathBuf, String> {
        let answer = match &lock(&self.0).running {
            Some((_, session)) => session.snapshot()?,
            None => return Err(NOT_RUNNING.into()),
        };
        answer
            .recv()
            .map_err(|e| e.to_string())?
            .save(dir, name, container, allow_spaces)
            .map_err(|e| e.to_string())
    }
}

fn finish(running: &mut Option<(ReplayJob, Session)>) {
    if let Some((_, session)) = running.take() {
        session.finish();
    }
}
