use crate::shared::lock;
use std::sync::{Arc, Mutex};

use chrono::Local;
use rollive_output::{EncoderPool, LinkOptions, OutputError};
use rollive_setup::OutputCanvas;

use super::session::Session;
use super::status::StreamingStatus;
use super::stream_output::StreamOutput;

#[derive(Debug, Default)]
struct State {
    /// One per canvas somebody streams.
    sessions: Vec<(OutputCanvas, Session)>,
    started_at: Option<i64>,
}

/// Shared between commands and the status publisher; packets come from the shared encoders.
#[derive(Debug, Clone, Default)]
pub struct StreamingHandle(Arc<Mutex<State>>);

impl StreamingHandle {
    pub fn is_active(&self) -> bool {
        !lock(&self.0).sessions.is_empty()
    }

    pub fn status(&self) -> StreamingStatus {
        let state = lock(&self.0);
        StreamingStatus {
            active: !state.sessions.is_empty(),
            started_at: state.started_at,
            links: state.sessions.iter().flat_map(|(_, s)| s.links()).collect(),
            fallback: state.sessions.iter().any(|(_, s)| s.fallback()),
        }
    }

    pub fn start(
        &self,
        pool: &EncoderPool,
        outputs: Vec<StreamOutput>,
        options: LinkOptions,
    ) -> Result<StreamingStatus, OutputError> {
        {
            let mut state = lock(&self.0);
            if state.sessions.is_empty() {
                let mut sessions = Vec::with_capacity(outputs.len());
                for output in outputs {
                    sessions.push((
                        output.canvas,
                        Session::start(pool, &output.request, output.targets, options)?,
                    ));
                }
                state.sessions = sessions;
                state.started_at = Some(Local::now().timestamp_millis());
            }
        }
        Ok(self.status())
    }

    /// Follows a change of streamed destinations while live; does nothing when stopped.
    pub fn sync(
        &self,
        pool: &EncoderPool,
        mut outputs: Vec<StreamOutput>,
        options: LinkOptions,
    ) -> Result<(), OutputError> {
        let mut state = lock(&self.0);
        if state.sessions.is_empty() {
            return Ok(());
        }
        for (canvas, session) in &mut state.sessions {
            let own = outputs.iter().position(|o| o.canvas == *canvas);
            session.sync(own.map_or_else(Vec::new, |i| outputs.remove(i).targets));
        }
        for output in outputs {
            let session = Session::start(pool, &output.request, output.targets, options)?;
            state.sessions.push((output.canvas, session));
        }
        Ok(())
    }

    pub fn stop(&self) -> StreamingStatus {
        let sessions = {
            let mut state = lock(&self.0);
            state.started_at = None;
            std::mem::take(&mut state.sessions)
        };
        for (_, session) in sessions {
            session.finish();
        }
        self.status()
    }
}
