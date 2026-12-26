use std::collections::HashMap;
use std::path::PathBuf;

use rollive_media::Picture;
use rollive_output::{
    EncoderPool, KeyedPicture, OutputError, OutputRequest, PictureKey, RecordingPlan, SplitPolicy,
};
use rollive_scene::SourceId;
use rollive_setup::{ColorSettings, OutputCanvas};

use super::recording_job::RecordingJob;
use super::safe_name::safe_name;
use super::session::{Finished, Session};
use crate::encoding::{audio_settings, video_settings_for};

/// One source's own recording: its private encoders and the session writing them.
#[derive(Debug)]
struct IsoSource {
    name: String,
    pool: EncoderPool,
    session: Session,
}

/// One extra recording per source, created when the source's first frame or samples arrive.
#[derive(Debug)]
pub struct Iso {
    dir: PathBuf,
    job: RecordingJob,
    sources: HashMap<SourceId, IsoSource>,
}

const SOURCE_TRACK: usize = 0;

impl Iso {
    pub fn new(dir: PathBuf, job: RecordingJob) -> Self {
        Self {
            dir,
            job,
            sources: HashMap::new(),
        }
    }

    fn source(&mut self, id: SourceId, name: &str, size: Option<(u32, u32)>) -> Option<&IsoSource> {
        if !self.sources.contains_key(&id) {
            let file = format!("{} {}", safe_name(name), self.sources.len() + 1);
            let job = &self.job;
            let request = OutputRequest {
                video: size
                    .map(|(w, h)| video_settings_for((w, h), job.rate, job.color, &job.encoder)),
                audio: vec![audio_settings(SOURCE_TRACK, job.audio_kbps)],
            };
            let plan = RecordingPlan {
                dir: self.dir.clone(),
                split: SplitPolicy::NONE,
                titles: Vec::new(),
                ..job.plan.clone()
            };
            let pool = EncoderPool::default();
            let session = Session::start(&pool, &request, plan, Box::new(move || file.clone()))
                .inspect_err(|e| tracing::warn!(error = %e, "source recording failed"))
                .ok()?;
            self.sources.insert(
                id,
                IsoSource {
                    name: name.to_string(),
                    pool,
                    session,
                },
            );
        }
        self.sources.get(&id)
    }

    /// The planes every source's video is converted to.
    pub fn color(&self) -> ColorSettings {
        self.job.color
    }

    pub fn push_video(&mut self, id: SourceId, name: &str, picture: impl Picture + 'static) {
        let key = PictureKey {
            canvas: OutputCanvas::Main,
            size: picture.size(),
            color: self.job.color,
        };
        if let Some(source) = self.source(id, name, Some(key.size)) {
            source.pool.push_video(KeyedPicture::new(key, picture));
        }
    }

    /// Counts a picture the render could not hand over to a recording already running.
    pub fn skip_video(&self, id: SourceId) {
        if let Some(source) = self.sources.get(&id) {
            source.pool.skip_video();
        }
    }

    pub fn push_audio(&mut self, id: SourceId, name: &str, samples: Vec<f32>) {
        if let Some(source) = self.source(id, name, None) {
            source.pool.push_audio(&[samples]);
        }
    }

    pub fn set_paused(&self, paused: bool) {
        for source in self.sources.values() {
            source.session.set_paused(paused);
        }
    }

    /// Finishes every source recording; returns `(source name, file)` pairs.
    pub fn finish(self) -> Result<Vec<(String, PathBuf)>, OutputError> {
        let mut files = Vec::new();
        for source in self.sources.into_values() {
            let Finished {
                files: mut written, ..
            } = source.session.finish()?;
            if let Some(file) = written.pop() {
                files.push((source.name, file));
            }
        }
        files.sort();
        Ok(files)
    }

    pub fn slow_disk(&self) -> bool {
        self.sources.values().any(|s| s.session.slow_disk())
    }

    pub fn queued_ms(&self) -> u64 {
        self.sources
            .values()
            .map(|s| s.session.queued_ms())
            .max()
            .unwrap_or(0)
    }

    pub fn dir(&self) -> &PathBuf {
        &self.dir
    }
}
