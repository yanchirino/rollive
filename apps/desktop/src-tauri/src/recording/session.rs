use std::path::PathBuf;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};

use rollive_output::{
    EncoderPool, Marker, OutputError, OutputRequest, PoolEvent, Recorder, RecordingPlan,
};

use super::session_stats::SessionStats;
use crate::shared::{PoolFeed, PoolTask, PoolWorker, lock};

#[derive(Debug)]
enum Control {
    Pause(bool),
    Marker(String),
    Cut(String),
    Split,
}

/// Everything a finished recording produced.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Finished {
    pub files: Vec<PathBuf>,
    pub markers: Vec<Marker>,
    pub cuts: Vec<Marker>,
    pub duration_ms: i64,
}

/// A recorder on its own thread reading shared-encoder packets; commands are queued, never
/// handled inline.
#[derive(Debug)]
pub struct Session {
    worker: PoolWorker<Control, Result<Finished, OutputError>>,
    stats: Arc<Mutex<SessionStats>>,
}

struct Recording {
    recorder: Recorder,
    finished: Finished,
    failed: Option<String>,
    stats: Arc<Mutex<SessionStats>>,
}

impl PoolTask for Recording {
    type Message = Control;

    fn event(&mut self, event: PoolEvent) -> Result<(), OutputError> {
        if self.failed.is_none() {
            match event {
                PoolEvent::Packet(packet) => self.recorder.write(packet)?,
                PoolEvent::Error(error) => self.failed = Some(error),
            }
        }
        *lock(&self.stats) = SessionStats {
            bytes: self.recorder.total_bytes(),
            elapsed_ms: self.recorder.elapsed_ms(),
        };
        Ok(())
    }

    fn message(&mut self, control: Control) {
        let recorder = &mut self.recorder;
        match control {
            Control::Pause(true) => recorder.pause(),
            Control::Pause(false) => recorder.resume(),
            Control::Marker(title) => {
                self.finished.markers.push(Marker {
                    at_ms: recorder.elapsed_ms(),
                    title: title.clone(),
                });
                recorder.mark(title);
            }
            Control::Cut(title) => self.finished.cuts.push(Marker {
                at_ms: recorder.elapsed_ms(),
                title,
            }),
            Control::Split => recorder.split(),
        }
    }
}

impl Session {
    /// libav contexts are not `Send`, so the recorder is created and lives on the worker thread.
    pub fn start(
        pool: &EncoderPool,
        request: &OutputRequest,
        plan: RecordingPlan,
        namer: Box<dyn FnMut() -> String + Send>,
    ) -> Result<Self, OutputError> {
        let (ready, started) = mpsc::channel();
        let stats = Arc::new(Mutex::new(SessionStats::default()));
        let shared = Arc::clone(&stats);
        let worker = PoolWorker::spawn(pool, request, move |feed: PoolFeed<Control>| {
            let specs = feed.subscription().specs().to_vec();
            match Recorder::start(plan, specs, namer) {
                Ok(recorder) => {
                    let _ = ready.send(Ok(()));
                    let task = Recording {
                        recorder,
                        finished: Finished::default(),
                        failed: None,
                        stats: shared,
                    };
                    run(task, feed)
                }
                Err(error) => {
                    let _ = ready.send(Err(error));
                    Err(OutputError::NoEncoder)
                }
            }
        })?;
        started.recv().map_err(|_| OutputError::NoEncoder)??;
        Ok(Self { worker, stats })
    }

    fn send(&self, message: Control) {
        let _ = self.worker.send(message);
    }

    pub fn fallback(&self) -> bool {
        self.worker.fallback()
    }

    pub fn stats(&self) -> SessionStats {
        *lock(&self.stats)
    }

    /// The disk cannot keep up and the encoders wait for the recording.
    pub fn slow_disk(&self) -> bool {
        self.worker.is_stalled()
    }

    pub fn queued_ms(&self) -> u64 {
        self.worker.queued_ms()
    }

    pub fn set_paused(&self, paused: bool) {
        self.send(Control::Pause(paused));
    }

    pub fn mark(&self, title: String) {
        self.send(Control::Marker(title));
    }

    pub fn cut(&self, scene: String) {
        self.send(Control::Cut(scene));
    }

    pub fn split(&self) {
        self.send(Control::Split);
    }

    /// Leaves the encoders, writes what they still hand over and closes the files.
    pub fn finish(self) -> Result<Finished, OutputError> {
        self.worker.finish().unwrap_or(Err(OutputError::NoEncoder))
    }
}

fn run(mut task: Recording, feed: PoolFeed<Control>) -> Result<Finished, OutputError> {
    feed.drive(&mut task)?;
    for event in feed.leave() {
        task.event(event)?;
    }
    if let Some(error) = task.failed {
        tracing::error!(%error, "recording encoder stopped");
    }
    let mut finished = task.finished;
    finished.duration_ms = task.recorder.elapsed_ms();
    finished.files = task.recorder.finish()?;
    Ok(finished)
}
