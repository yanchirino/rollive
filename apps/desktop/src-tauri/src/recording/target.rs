use std::path::{Path, PathBuf};

use rollive_output::{FilenameContext, RecordingPlan, SplitPolicy};
use rollive_setup::Setup;

use super::naming::Naming;
use super::recording_job::RecordingJob;
use crate::encoding::{recording_encoder, recording_request, vertical_request};

const APP_FOLDER: &str = "Rollive";
const MICROS_PER_MINUTE: i64 = 60_000_000;
const BYTES_PER_MEGABYTE: u64 = 1024 * 1024;

pub fn default_recordings_dir(movies: &Path) -> PathBuf {
    movies.join(APP_FOLDER)
}

/// The setup's folder, or the default one when none is set.
pub fn recordings_dir(setup: &Setup, movies: &Path) -> PathBuf {
    if setup.recording.folder.is_empty() {
        default_recordings_dir(movies)
    } else {
        PathBuf::from(&setup.recording.folder)
    }
}

/// One entry per recorded track, named as the setup names it.
pub fn track_titles(setup: &Setup) -> Vec<String> {
    setup
        .recording
        .track_indexes()
        .into_iter()
        .map(|t| setup.audio.track_names[t].clone())
        .collect()
}

/// Time wins when both limits are set, as only one split is used.
pub fn split_policy(setup: &Setup) -> SplitPolicy {
    let recording = &setup.recording;
    if recording.split_minutes > 0 {
        SplitPolicy {
            max_time_us: i64::from(recording.split_minutes) * MICROS_PER_MINUTE,
            max_bytes: 0,
        }
    } else {
        SplitPolicy {
            max_time_us: 0,
            max_bytes: u64::from(recording.split_megabytes) * BYTES_PER_MEGABYTE,
        }
    }
}

pub fn filename_context(setup: &Setup) -> FilenameContext {
    FilenameContext {
        rate: setup.video.frame_rate(),
        base: setup.video.base(),
        output: setup.video.output(),
        format: setup.video.color.format,
    }
}

pub fn recording_plan(setup: &Setup, dir: &Path) -> RecordingPlan {
    RecordingPlan {
        dir: dir.to_path_buf(),
        container: setup.recording.container,
        split: split_policy(setup),
        titles: track_titles(setup),
        comment: None,
        allow_spaces: setup.recording.allow_spaces,
    }
}

pub fn recording_job(setup: &Setup, dir: &Path) -> RecordingJob {
    RecordingJob {
        plan: recording_plan(setup, dir),
        request: recording_request(setup),
        naming: Naming::of(setup),
        vertical: setup.scenes.vertical.map(|_| {
            (
                vertical_request(setup, recording_request(setup)),
                Naming::of_vertical(setup),
            )
        }),
        iso: setup.recording.iso,
        rate: setup.video.frame_rate(),
        size: setup.video.output(),
        color: setup.video.color,
        encoder: recording_encoder(setup).clone(),
        audio_kbps: setup.recording.audio_kbps,
    }
}
