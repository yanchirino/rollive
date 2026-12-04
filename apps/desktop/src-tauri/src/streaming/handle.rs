use crate::shared::lock;
use std::sync::{Arc, Mutex};

use chrono::Local;
use rollive_output::{EncoderPool, LinkOptions, OutputError, OutputRequest};

use super::session::Session;
use super::status::StreamingStatus;
use super::target::Target;

#[derive(Debug, Default)]
struct State {
    session: Option<Session>,
    started_at: Option<i64>,
}

/// Shared between commands and the status publisher; packets come from the shared encoders.
#[derive(Debug, Clone, Default)]
pub struct StreamingHandle(Arc<Mutex<State>>);

impl StreamingHandle {
    pub fn is_active(&self) -> bool {
        lock(&self.0).session.is_some()
    }

    pub fn status(&self) -> StreamingStatus {
        let state = lock(&self.0);
        StreamingStatus {
            active: state.session.is_some(),
            started_at: state.started_at,
            links: state.session.as_ref().map_or_else(Vec::new, Session::links),
            fallback: state.session.as_ref().is_some_and(Session::fallback),
        }
    }

    pub fn start(
        &self,
        pool: &EncoderPool,
        request: &OutputRequest,
        targets: Vec<Target>,
        options: LinkOptions,
    ) -> Result<StreamingStatus, OutputError> {
        {
            let mut state = lock(&self.0);
            if state.session.is_none() {
                state.session = Some(Session::start(pool, request, targets, options)?);
                state.started_at = Some(Local::now().timestamp_millis());
            }
        }
        Ok(self.status())
    }

    /// Follows a change of streamed destinations while live; does nothing when stopped.
    pub fn sync(&self, targets: Vec<Target>) {
        if let Some(session) = lock(&self.0).session.as_mut() {
            session.sync(targets);
        }
    }

    pub fn stop(&self) -> StreamingStatus {
        let session = {
            let mut state = lock(&self.0);
            state.started_at = None;
            state.session.take()
        };
        if let Some(session) = session {
            session.finish();
        }
        self.status()
    }
}
