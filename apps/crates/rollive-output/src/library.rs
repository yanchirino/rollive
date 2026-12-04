use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use ffmpeg_next::{format, media};
use rollive_media::units::MS_PER_SECOND;
use rollive_setup::RecordingContainer;

use crate::duration::duration_ms;
use crate::error::OutputError;
use crate::libav::init_libav;
use crate::marker::Marker;
use crate::paths::is_in_progress;
use crate::recording_info::RecordingInfo;
use crate::remux::{COMMENT_KEY, RECOVERED_TAG};
use crate::replay_buffer::REPLAY_TAG;

/// Name of the program file inside an ISO session folder.
pub const PROGRAM_STEM: &str = "Programa";
const TITLE_KEY: &str = "title";

/// Every finished recording in `dir`, newest first: loose files of any recording container and
/// ISO session folders.
pub fn scan(dir: &Path) -> Result<Vec<RecordingInfo>, OutputError> {
    init_libav()?;
    let mut found = Vec::new();
    if !dir.exists() {
        return Ok(found);
    }
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            let program = RecordingContainer::ALL
                .iter()
                .map(|c| path.join(format!("{PROGRAM_STEM}.{}", c.extension())))
                .find(|p| p.exists());
            if let Some(program) = program {
                found.push(probe_session(&path, &program)?);
            }
        } else if is_finished_media(&path) {
            found.push(probe(&path, None, size(&path), Vec::new())?);
        }
    }
    found.sort_by_key(|r| std::cmp::Reverse(r.modified_ms));
    Ok(found)
}

fn is_finished_media(path: &Path) -> bool {
    let known = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| RecordingContainer::ALL.iter().any(|c| c.extension() == e));
    known && !is_in_progress(path)
}

fn size(path: &Path) -> u64 {
    fs::metadata(path).map_or(0, |m| m.len())
}

fn probe_session(folder: &Path, program: &Path) -> Result<RecordingInfo, OutputError> {
    let mut tracks = Vec::new();
    let mut total = 0;
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        total += size(&path);
        if is_finished_media(&path) && path != program {
            tracks.push(stem(&path));
        }
    }
    tracks.sort();
    let name = folder
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    let mut info = probe(program, Some(folder.to_path_buf()), total, tracks)?;
    info.name = name;
    Ok(info)
}

fn probe(
    path: &Path,
    folder: Option<PathBuf>,
    size_bytes: u64,
    iso_tracks: Vec<String>,
) -> Result<RecordingInfo, OutputError> {
    let input = format::input(path)?;
    let video = input.streams().best(media::Type::Video);
    let (width, height, fps, codec) = video.map_or((0, 0, 0.0, String::new()), |stream| {
        let codec = stream.parameters().id().name().to_string();
        let (w, h) = ffmpeg_next::codec::context::Context::from_parameters(stream.parameters())
            .ok()
            .and_then(|context| context.decoder().video().ok())
            .map_or((0, 0), |v| (v.width(), v.height()));
        let rate = stream.avg_frame_rate();
        let fps = if rate.denominator() == 0 {
            0.0
        } else {
            f64::from(rate)
        };
        (w, h, fps, codec)
    });
    let markers = input
        .chapters()
        .map(|c| {
            let base = c.time_base();
            let at_ms = c.start() * MS_PER_SECOND.cast_signed() * i64::from(base.numerator())
                / i64::from(base.denominator().max(1));
            Marker {
                at_ms,
                title: c.metadata().get(TITLE_KEY).unwrap_or_default().to_string(),
            }
        })
        .collect();
    let comment = input.metadata().get(COMMENT_KEY).map(str::to_string);
    let recovered = comment.as_deref() == Some(RECOVERED_TAG);
    let modified_ms = fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX));
    let name = stem(path);
    Ok(RecordingInfo {
        replay: comment.as_deref() == Some(REPLAY_TAG),
        name,
        path: path.to_string_lossy().into_owned(),
        folder: folder.map(|f| f.to_string_lossy().into_owned()),
        size_bytes,
        duration_ms: duration_ms(&input),
        width,
        height,
        fps,
        codec,
        recovered,
        modified_ms,
        markers,
        iso_tracks,
    })
}

fn stem(path: &Path) -> String {
    path.file_stem()
        .map_or_else(String::new, |s| s.to_string_lossy().into_owned())
}
