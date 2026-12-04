use std::path::Path;

use ffmpeg_next::Dictionary;
use rollive_setup::RecordingContainer;

use super::container_format::ContainerFormat;
use crate::error::OutputError;
use crate::hybrid_mp4::HybridWriter;
use crate::marker::Marker;
use crate::muxer::Muxer;
use crate::stream_spec::StreamSpec;
use crate::track_packet::TrackPacket;

/// One recording file in any container, counting the bytes it writes.
#[allow(missing_debug_implementations, reason = "libav contexts are not Debug")]
pub(crate) enum RecordingWriter {
    Hybrid(HybridWriter),
    Libav { muxer: Muxer, written: u64 },
}

impl RecordingWriter {
    pub fn create(
        path: &Path,
        container: RecordingContainer,
        specs: &[StreamSpec],
        comment: Option<&str>,
    ) -> Result<Self, OutputError> {
        match ContainerFormat::of(container) {
            ContainerFormat::Hybrid(flavor) => Ok(Self::Hybrid(HybridWriter::create(
                path, flavor, specs, comment,
            )?)),
            ContainerFormat::Libav { format, option } => {
                let mut options = Dictionary::new();
                if let Some((key, value)) = option {
                    options.set(key, value);
                }
                let muxer = Muxer::open(&path.to_string_lossy(), format, specs, options, comment)?;
                Ok(Self::Libav { muxer, written: 0 })
            }
        }
    }

    pub fn write(&mut self, packet: &TrackPacket) -> Result<(), OutputError> {
        match self {
            Self::Hybrid(writer) => writer.write(packet),
            Self::Libav { muxer, written } => {
                *written += packet.packet.size() as u64;
                muxer.write(packet)
            }
        }
    }

    pub fn bytes_written(&self) -> u64 {
        match self {
            Self::Hybrid(writer) => writer.bytes_written(),
            Self::Libav { written, .. } => *written,
        }
    }

    /// Closes the file with `markers` as chapters where the container keeps them.
    pub fn finish(self, markers: &[Marker], duration_ms: i64) -> Result<(), OutputError> {
        match self {
            Self::Hybrid(writer) => writer.finish(markers),
            Self::Libav { muxer, .. } => muxer.finish_with_chapters(markers, duration_ms),
        }
    }
}
