use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use rollive_media::Frame;
use rollive_scene::SourceId;

use super::ext_filters::ExtFilters;
use super::ext_job::ExtJob;
use super::ext_sources::ExtSources;

const THREAD_NAME: &str = "rollive-extensions";

type Finished = Arc<Mutex<HashMap<SourceId, Frame>>>;

/// Runs extension sources and filters on their own thread so a slow extension never holds up
/// the render: jobs queued while one runs merge into the next, and the render picks up whatever
/// pictures have finished.
#[derive(Debug)]
pub struct ExtWorker {
    jobs: Sender<ExtJob>,
    finished: Finished,
}

impl Default for ExtWorker {
    fn default() -> Self {
        Self::new()
    }
}

impl ExtWorker {
    pub fn new() -> Self {
        let (jobs, queue) = mpsc::channel();
        let finished = Finished::default();
        let published = Arc::clone(&finished);
        thread::Builder::new()
            .name(THREAD_NAME.into())
            .spawn(move || work(&queue, &published))
            .expect("spawning the extension thread");
        Self { jobs, finished }
    }

    pub fn submit(&self, job: ExtJob) {
        let _ = self.jobs.send(job);
    }

    /// The latest picture each source finished since the last call.
    pub fn take(&self) -> Vec<(SourceId, Frame)> {
        self.finished
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .drain()
            .collect()
    }
}

fn work(queue: &Receiver<ExtJob>, finished: &Finished) {
    let mut filters = ExtFilters::default();
    let mut sources = ExtSources::default();
    while let Ok(mut job) = queue.recv() {
        while let Ok(newer) = queue.try_recv() {
            job.absorb(newer);
        }
        let extensions = &job.extensions;
        let lookup = |id: &str| extensions.get(id).cloned();
        let mut frames = filters.refresh(&job.chains, &lookup, job.now);
        for (id, frame) in job.uploads {
            let chain = job.chains.get(&id).cloned().unwrap_or_default();
            frames.push((id, filters.process(id, chain, frame, &lookup, job.now)));
        }
        let shown = job.sources.iter().map(|(id, config)| (*id, config));
        frames.extend(sources.frames(shown, &lookup, job.now));
        finished
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .extend(frames);
    }
}
