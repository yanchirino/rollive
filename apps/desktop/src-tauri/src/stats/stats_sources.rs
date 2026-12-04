use std::path::Path;
use std::time::Instant;

use rollive_output::EncoderPool;
use tauri::{AppHandle, Manager};

use super::commands::DiskFreeState;
use super::disk_estimate::{estimate_kbps, seconds_left};
use super::system_stats::SystemStats;
use crate::library::folder_storage;
use crate::preview::PreviewHandle;
use crate::recording::{RecordingHandle, SessionStats, recordings_dir};
use crate::setups::SetupFeed;
use crate::shared::lock;

/// The app state the statistics read besides the machine numbers.
#[derive(Debug)]
pub struct StatsSources<'a> {
    pub preview: &'a PreviewHandle,
    pub pool: &'a EncoderPool,
    pub recording: &'a RecordingHandle,
    pub disk: &'a DiskFreeState,
    pub setups: &'a SetupFeed,
}

impl<'a> StatsSources<'a> {
    pub fn of(app: &'a AppHandle) -> Self {
        Self {
            preview: app.state::<PreviewHandle>().inner(),
            pool: app.state::<EncoderPool>().inner(),
            recording: app.state::<RecordingHandle>().inner(),
            disk: app.state::<DiskFreeState>().inner(),
            setups: app.state::<SetupFeed>().inner(),
        }
    }

    /// Fills `machine` with the render, encoder, recording and disk numbers; `movies` is the
    /// user's videos folder the recordings live under.
    pub fn collect(&self, machine: SystemStats, movies: Option<&Path>) -> SystemStats {
        let render = self.preview.render_stats();
        let encoders = self.pool.stats();
        let recording_kbps = self.recording.stats().map_or(0, SessionStats::kbps);
        let setup = self.setups.setup();
        let estimate = if recording_kbps > 0 {
            recording_kbps
        } else {
            setup.as_deref().map_or(0, estimate_kbps)
        };
        let free = setup.as_deref().zip(movies).map_or(0, |(setup, movies)| {
            lock(self.disk).free_bytes(&recordings_dir(setup, movies), Instant::now(), |dir| {
                folder_storage(dir).map_or(0, |s| s.free_bytes)
            })
        });
        SystemStats {
            fps: render.fps,
            render_ms: render.render_ms,
            readback_ms: render.readback_ms,
            rendered_frames: render.rendered_frames,
            lagged_frames: render.lagged_frames,
            encoded_frames: encoders.total_frames,
            skipped_frames: encoders.skipped_frames,
            recording_kbps,
            recording_queue_ms: self.recording.queued_ms(),
            slow_disk: self.recording.status().slow_disk,
            estimate_kbps: estimate,
            disk_free_bytes: free,
            disk_seconds_left: seconds_left(free, estimate),
            ..machine
        }
    }
}
