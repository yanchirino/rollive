use std::collections::HashSet;
use std::path::PathBuf;

use super::part::Part;
use super::recording_plan::RecordingPlan;
use crate::error::OutputError;
use crate::marker::Marker;
use crate::stream_spec::{StreamSpec, has_video};
use crate::timeline::Rebaser;
use crate::track::Track;
use crate::track_packet::TrackPacket;

/// Audio of the closing part may arrive this long after the cut before the part is closed
/// anyway.
const CLOSE_GRACE_US: i64 = 1_000_000;

/// A part that stopped taking video at `cut_us` and still takes the audio stamped before it.
#[allow(missing_debug_implementations, reason = "libav contexts are not Debug")]
struct Closing {
    part: Part,
    cut_us: i64,
    waiting: HashSet<Track>,
}

/// Writes one recording from shared-encoder packets: its own timeline, pauses, chapters and
/// splits at keyframes into parts named when they open; the encoder is never touched, and audio
/// stamped before a cut still lands in the part it belongs to.
#[allow(missing_debug_implementations, reason = "libav contexts are not Debug")]
pub struct Recorder {
    plan: RecordingPlan,
    specs: Vec<StreamSpec>,
    namer: Box<dyn FnMut() -> String + Send>,
    rebaser: Rebaser,
    current: Part,
    closing: Option<Closing>,
    files: Vec<PathBuf>,
    split_requested: bool,
    written: bool,
    finished_bytes: u64,
}

impl Recorder {
    /// `namer` gives the base name of each part as it opens.
    pub fn start(
        plan: RecordingPlan,
        mut specs: Vec<StreamSpec>,
        mut namer: Box<dyn FnMut() -> String + Send>,
    ) -> Result<Self, OutputError> {
        for spec in &mut specs {
            if let Track::Audio(index) = spec.track {
                spec.title = plan.titles.get(index).filter(|t| !t.is_empty()).cloned();
            }
        }
        let has_video = has_video(&specs);
        let current = Part::open(&plan, &specs, &namer(), 0)?;
        Ok(Self {
            plan,
            specs,
            namer,
            rebaser: Rebaser::new(has_video),
            current,
            closing: None,
            files: Vec::new(),
            split_requested: false,
            written: false,
            finished_bytes: 0,
        })
    }

    pub fn elapsed_ms(&self) -> i64 {
        self.rebaser.elapsed_ms()
    }

    /// Bytes of the part being written.
    pub fn bytes_written(&self) -> u64 {
        self.current.bytes_written()
    }

    /// Bytes of every part so far.
    pub fn total_bytes(&self) -> u64 {
        let closing = self.closing.as_ref().map_or(0, |c| c.part.bytes_written());
        self.finished_bytes + closing + self.current.bytes_written()
    }

    pub fn pause(&mut self) {
        self.rebaser.pause();
    }

    pub fn resume(&mut self) {
        self.rebaser.resume();
    }

    /// Closes the current part at the next keyframe.
    pub fn split(&mut self) {
        self.split_requested = true;
    }

    /// A chapter at the current time of the part being written.
    pub fn mark(&mut self, title: String) {
        let at_ms = self.current.elapsed_ms();
        self.current.markers.push(Marker { at_ms, title });
    }

    pub fn write(&mut self, packet: TrackPacket) -> Result<(), OutputError> {
        for packet in self.rebaser.rebase(packet) {
            self.write_rebased(&packet)?;
        }
        Ok(())
    }

    fn write_rebased(&mut self, packet: &TrackPacket) -> Result<(), OutputError> {
        let at = packet.micros();
        if let Some(closing) = &mut self.closing {
            if packet.track != Track::Video && at < closing.cut_us {
                return closing.part.write(packet);
            }
            closing.waiting.remove(&packet.track);
            if closing.waiting.is_empty() || at - closing.cut_us > CLOSE_GRACE_US {
                self.close_previous()?;
            }
        }
        let due = self.plan.split.should_split(
            packet,
            self.current.bytes_written(),
            self.current.start_us,
            self.split_requested,
        );
        if due && self.written {
            self.close_previous()?;
            let next = Part::open(&self.plan, &self.specs, &(self.namer)(), at)?;
            let part = std::mem::replace(&mut self.current, next);
            let waiting = self
                .specs
                .iter()
                .map(|s| s.track)
                .filter(|t| *t != Track::Video)
                .collect();
            self.closing = Some(Closing {
                part,
                cut_us: at,
                waiting,
            });
            self.split_requested = false;
        }
        self.written = true;
        self.current.write(packet)
    }

    fn close_previous(&mut self) -> Result<(), OutputError> {
        if let Some(closing) = self.closing.take() {
            self.finished_bytes += closing.part.bytes_written();
            self.files.push(closing.part.finish()?);
        }
        Ok(())
    }

    /// Closes every part; returns the files in order.
    pub fn finish(mut self) -> Result<Vec<PathBuf>, OutputError> {
        self.close_previous()?;
        self.files.push(self.current.finish()?);
        Ok(self.files)
    }
}
