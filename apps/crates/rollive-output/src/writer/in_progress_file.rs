use std::fs;
use std::path::{Path, PathBuf};

use rollive_setup::RecordingContainer;

use super::recording_writer::RecordingWriter;
use crate::error::OutputError;
use crate::marker::Marker;
use crate::naming::find_best_filename;
use crate::paths::{final_path, in_progress_path};
use crate::stream_spec::StreamSpec;
use crate::track_packet::TrackPacket;

/// A recording file written under its in-progress name and renamed once finished, so an
/// interrupted one is always recognisable and recoverable.
#[allow(missing_debug_implementations, reason = "libav contexts are not Debug")]
pub(crate) struct InProgressFile {
    writer: RecordingWriter,
    path: PathBuf,
}

impl InProgressFile {
    /// Opens `name` (made unique) in `dir`, creating the folder when missing.
    pub(crate) fn create(
        dir: &Path,
        name: &str,
        container: RecordingContainer,
        allow_spaces: bool,
        specs: &[StreamSpec],
        comment: Option<&str>,
    ) -> Result<Self, OutputError> {
        fs::create_dir_all(dir)?;
        let extension = container.extension();
        let name = find_best_filename(dir, name, extension, allow_spaces);
        let path = in_progress_path(dir, &name, extension);
        let writer = RecordingWriter::create(&path, container, specs, comment)?;
        Ok(Self { writer, path })
    }

    pub(crate) fn write(&mut self, packet: &TrackPacket) -> Result<(), OutputError> {
        self.writer.write(packet)
    }

    pub(crate) fn bytes_written(&self) -> u64 {
        self.writer.bytes_written()
    }

    /// Closes the file with `markers` as chapters and gives it its final name.
    pub(crate) fn finish(
        self,
        markers: &[Marker],
        duration_ms: i64,
    ) -> Result<PathBuf, OutputError> {
        self.writer.finish(markers, duration_ms)?;
        let target = final_path(&self.path);
        fs::rename(&self.path, &target)?;
        Ok(target)
    }
}
