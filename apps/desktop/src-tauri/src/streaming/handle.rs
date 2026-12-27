use crate::shared::lock;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use chrono::Local;
use rollive_output::{EncoderPool, LinkOptions, OutputError};
use rollive_setup::OutputCanvas;
use uuid::Uuid;

use super::session::Session;
use super::status::StreamingStatus;
use super::stream_output::StreamOutput;
use super::target::Target;

#[derive(Debug, Default)]
struct State {
    /// One per canvas somebody streams.
    sessions: Vec<(OutputCanvas, Session)>,
    /// The canvas each destination got first. A platform cannot follow a change of resolution, so
    /// it holds until the stream stops, whatever the setup says meanwhile.
    formats: HashMap<Uuid, OutputCanvas>,
    started_at: Option<i64>,
}

impl State {
    fn vertical(&self) -> impl Iterator<Item = Uuid> {
        let formats = self.formats.iter();
        formats.filter_map(|(id, canvas)| (*canvas == OutputCanvas::Vertical).then_some(*id))
    }

    fn pin(&mut self, output: &StreamOutput) {
        for target in &output.targets {
            self.formats.entry(target.id).or_insert(output.canvas);
        }
    }
}

/// Shared between commands and the status publisher; packets come from the shared encoders.
#[derive(Debug, Clone, Default)]
pub struct StreamingHandle(Arc<Mutex<State>>);

impl StreamingHandle {
    pub fn is_active(&self) -> bool {
        !lock(&self.0).sessions.is_empty()
    }

    /// Whether a destination is receiving the vertical canvas now.
    pub fn streams_vertical(&self) -> bool {
        let state = lock(&self.0);
        let mut sessions = state.sessions.iter();
        sessions.any(|(canvas, s)| *canvas == OutputCanvas::Vertical && !s.is_idle())
    }

    /// Whether any of `destinations` has to get the vertical canvas until the stream stops.
    pub fn holds_vertical(&self, destinations: &[Uuid]) -> bool {
        lock(&self.0)
            .vertical()
            .any(|id| destinations.contains(&id))
    }

    pub fn status(&self) -> StreamingStatus {
        let state = lock(&self.0);
        StreamingStatus {
            active: !state.sessions.is_empty(),
            started_at: state.started_at,
            links: state
                .sessions
                .iter()
                .flat_map(|(canvas, s)| s.links(*canvas))
                .collect(),
            vertical: state.vertical().collect(),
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
                    state.pin(&output);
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
        outputs: &[StreamOutput],
        options: LinkOptions,
    ) -> Result<(), OutputError> {
        let mut state = lock(&self.0);
        if state.sessions.is_empty() {
            return Ok(());
        }
        for output in outputs {
            state.pin(output);
        }
        let State {
            sessions, formats, ..
        } = &mut *state;
        let of_canvas = |canvas: OutputCanvas| -> Vec<Target> {
            let targets = outputs.iter().flat_map(|o| &o.targets);
            targets
                .filter(|t| formats.get(&t.id) == Some(&canvas))
                .cloned()
                .collect()
        };
        for (canvas, session) in sessions.iter_mut() {
            session.sync(of_canvas(*canvas));
        }
        for output in outputs {
            let targets = of_canvas(output.canvas);
            if targets.is_empty() || sessions.iter().any(|(c, _)| *c == output.canvas) {
                continue;
            }
            let session = Session::start(pool, &output.request, targets, options)?;
            sessions.push((output.canvas, session));
        }
        Ok(())
    }

    pub fn stop(&self) -> StreamingStatus {
        let sessions = {
            let mut state = lock(&self.0);
            state.started_at = None;
            state.formats.clear();
            std::mem::take(&mut state.sessions)
        };
        for (_, session) in sessions {
            session.finish();
        }
        self.status()
    }
}
