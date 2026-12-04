use std::path::PathBuf;

use rollive_media::units::MICROS_PER_MS;

use crate::error::OutputError;
use crate::marker::Marker;
use crate::stream_spec::StreamSpec;
use crate::track_packet::TrackPacket;
use crate::writer::InProgressFile;

use super::recording_plan::RecordingPlan;

/// One file of a recording; its timestamps start at `start_us` of the recording.
#[allow(missing_debug_implementations, reason = "libav contexts are not Debug")]
pub struct Part {
    file: InProgressFile,
    pub start_us: i64,
    pub markers: Vec<Marker>,
    end_us: i64,
}

impl Part {
    pub fn open(
        plan: &RecordingPlan,
        specs: &[StreamSpec],
        name: &str,
        start_us: i64,
    ) -> Result<Self, OutputError> {
        let file = InProgressFile::create(
            &plan.dir,
            name,
            plan.container,
            plan.allow_spaces,
            specs,
            plan.comment.as_deref(),
        )?;
        Ok(Self {
            file,
            start_us,
            markers: Vec::new(),
            end_us: start_us,
        })
    }

    pub fn bytes_written(&self) -> u64 {
        self.file.bytes_written()
    }

    pub fn elapsed_ms(&self) -> i64 {
        (self.end_us - self.start_us) / MICROS_PER_MS
    }

    pub fn write(&mut self, packet: &TrackPacket) -> Result<(), OutputError> {
        let shifted = packet.shifted(self.start_us);
        self.end_us = self.end_us.max(packet.micros());
        self.file.write(&shifted)
    }

    pub fn finish(self) -> Result<PathBuf, OutputError> {
        let duration = self.elapsed_ms();
        self.file.finish(&self.markers, duration)
    }
}
