use crate::shared::lock;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use chrono::Local;
use rollive_media::Picture;
use rollive_output::{EncoderPool, FcpProject, OutputError, PROGRAM_STEM, fcpxml};
use rollive_scene::SourceId;
use rollive_setup::ColorSettings;

use super::iso::Iso;
use super::recording_job::RecordingJob;
use super::session::{Finished, Session};
use super::session_stats::SessionStats;
use super::status::RecordingStatus;

#[derive(Debug, Default)]
struct State {
    session: Option<Session>,
    vertical: Option<Session>,
    iso: Option<Iso>,
    name: String,
    job: Option<RecordingJob>,
    status: RecordingStatus,
}

impl State {
    /// The main recording and the vertical one, which are controlled together.
    fn sessions(&self) -> impl Iterator<Item = &Session> {
        self.session.iter().chain(&self.vertical)
    }

    fn status(&self) -> RecordingStatus {
        let slow_disk = self.sessions().any(Session::slow_disk)
            || self.iso.as_ref().is_some_and(Iso::slow_disk);
        RecordingStatus {
            slow_disk,
            ..self.status.clone()
        }
    }
}

/// Name of the vertical file inside an ISO session folder.
const VERTICAL_STEM: &str = "Vertical";
const FCPXML_EXTENSION: &str = "fcpxml";

/// Shared between commands, the render thread (ISO video) and the audio engine (ISO audio); the
/// program itself reaches the recording through the shared encoders.
#[derive(Debug, Clone, Default)]
pub struct RecordingHandle(Arc<Mutex<State>>);

impl RecordingHandle {
    pub fn status(&self) -> RecordingStatus {
        lock(&self.0).status()
    }

    pub fn is_active(&self) -> bool {
        lock(&self.0).session.is_some()
    }

    /// Bytes on every canvas and media time of the running recording.
    pub fn stats(&self) -> Option<SessionStats> {
        let state = lock(&self.0);
        let main = state.session.as_ref()?.stats();
        let vertical = state.vertical.as_ref().map_or(0, |s| s.stats().bytes);
        Some(SessionStats {
            bytes: main.bytes + vertical,
            ..main
        })
    }

    /// The fullest queue among the program and ISO recordings.
    pub fn queued_ms(&self) -> u64 {
        let state = lock(&self.0);
        let program = state.sessions().map(Session::queued_ms).max().unwrap_or(0);
        program.max(state.iso.as_ref().map_or(0, Iso::queued_ms))
    }

    /// With ISO, everything goes into a folder named after the session.
    pub fn start(
        &self,
        pool: &EncoderPool,
        job: RecordingJob,
    ) -> Result<RecordingStatus, OutputError> {
        let mut state = lock(&self.0);
        if state.session.is_none() {
            let now = Local::now();
            let name = job.naming.at(&now);
            let mut plan = job.plan.clone();
            let namer = if job.iso {
                plan.dir = plan.dir.join(&name);
                plan.split = rollive_output::SplitPolicy::NONE;
                Box::new(|| PROGRAM_STEM.to_string())
            } else {
                job.naming.namer()
            };
            let session = Session::start(pool, &job.request, plan.clone(), namer)?;
            if let Some((request, naming)) = &job.vertical {
                let namer = if job.iso {
                    Box::new(|| VERTICAL_STEM.to_string())
                } else {
                    naming.namer()
                };
                match Session::start(pool, request, plan.clone(), namer) {
                    Ok(vertical) => state.vertical = Some(vertical),
                    Err(error) => {
                        session.finish()?;
                        return Err(error);
                    }
                }
            }
            state.iso = job.iso.then(|| Iso::new(plan.dir.clone(), job.clone()));
            state.status = RecordingStatus {
                active: true,
                paused: false,
                started_at: Some(now.timestamp_millis()),
                files: Vec::new(),
                fallback: session.fallback()
                    || state.vertical.as_ref().is_some_and(Session::fallback),
                slow_disk: false,
            };
            state.session = Some(session);
            state.name = name;
            state.job = Some(job);
        }
        Ok(state.status())
    }

    pub fn set_paused(&self, paused: bool) -> RecordingStatus {
        let mut state = lock(&self.0);
        for session in state.sessions() {
            session.set_paused(paused);
        }
        if state.session.is_some() {
            state.status.paused = paused;
        }
        if let Some(iso) = &state.iso {
            iso.set_paused(paused);
        }
        state.status()
    }

    pub fn mark(&self, title: &str) {
        for session in lock(&self.0).sessions() {
            session.mark(title.to_owned());
        }
    }

    pub fn cut(&self, scene: String) {
        if let Some(session) = &lock(&self.0).session {
            session.cut(scene);
        }
    }

    /// Continues in a new file from the next keyframe.
    pub fn split(&self) {
        for session in lock(&self.0).sessions() {
            session.split();
        }
    }

    pub fn has_iso(&self) -> bool {
        lock(&self.0).iso.is_some()
    }

    /// The planes ISO video is converted to, while an ISO recording runs.
    pub fn iso_color(&self) -> Option<ColorSettings> {
        lock(&self.0).iso.as_ref().map(Iso::color)
    }

    pub fn push_iso_video(&self, id: SourceId, name: &str, picture: impl Picture + 'static) {
        if let Some(iso) = lock(&self.0).iso.as_mut() {
            iso.push_video(id, name, picture);
        }
    }

    /// Counts a picture of `id` the render could not hand over.
    pub fn skip_iso_video(&self, id: SourceId) {
        if let Some(iso) = lock(&self.0).iso.as_ref() {
            iso.skip_video(id);
        }
    }

    pub fn push_iso_audio(&self, id: SourceId, name: &str, samples: Vec<f32>) {
        if let Some(iso) = lock(&self.0).iso.as_mut() {
            iso.push_audio(id, name, samples);
        }
    }

    pub fn stop(&self) -> Result<(RecordingStatus, Finished), OutputError> {
        let (session, vertical, iso, name, job) = {
            let mut state = lock(&self.0);
            let name = std::mem::take(&mut state.name);
            (
                state.session.take(),
                state.vertical.take(),
                state.iso.take(),
                name,
                state.job.take(),
            )
        };
        let vertical = vertical.map(Session::finish);
        let mut finished = session
            .map(Session::finish)
            .transpose()?
            .unwrap_or_default();
        if let Some(vertical) = vertical {
            match vertical {
                Ok(vertical) => finished.files.extend(vertical.files),
                Err(error) => tracing::error!(%error, "vertical recording failed to finish"),
            }
        }
        if let (Some(iso), Some(job)) = (iso, job) {
            let dir = iso.dir().clone();
            let isos = iso.finish()?;
            let timeline = write_timeline(&dir, &name, &job, &finished, &isos)?;
            finished
                .files
                .extend(isos.into_iter().map(|(_, file)| file));
            finished.files.push(timeline);
        }
        let mut state = lock(&self.0);
        state.status = RecordingStatus {
            files: finished
                .files
                .iter()
                .map(|f| f.to_string_lossy().into_owned())
                .collect(),
            ..RecordingStatus::default()
        };
        Ok((state.status(), finished))
    }
}

fn write_timeline(
    dir: &Path,
    name: &str,
    job: &RecordingJob,
    finished: &Finished,
    isos: &[(String, PathBuf)],
) -> Result<PathBuf, OutputError> {
    let project = FcpProject {
        name: name.to_string(),
        rate: job.rate,
        width: job.size.0,
        height: job.size.1,
        duration_ms: finished.duration_ms,
        program: finished.files.first().cloned().unwrap_or_default(),
        isos: isos.to_vec(),
        cuts: finished.cuts.clone(),
        markers: finished.markers.clone(),
    };
    let path = dir.join(format!("{name}.{FCPXML_EXTENSION}"));
    fs::write(&path, fcpxml(&project))?;
    Ok(path)
}
