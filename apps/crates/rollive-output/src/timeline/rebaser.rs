use std::collections::HashMap;

use rollive_media::units::MICROS_PER_MS;

use crate::track::Track;
use crate::track_packet::TrackPacket;

const MIN_GAP_US: i64 = 1000;
/// Packets kept while waiting for the opening keyframe, so audio stamped after it but encoded
/// sooner is not lost.
const MAX_HELD: usize = 512;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Running,
    Paused,
    Resuming,
}

/// Moves packets of a shared encoder onto an output's own timeline: it starts at the first video
/// keyframe (or first packet without video), drops what arrives earlier, and a pause removes
/// its gap, resuming at the next keyframe one frame after the last packet kept.
#[derive(Debug, Clone)]
pub(crate) struct Rebaser {
    has_video: bool,
    offset_us: Option<i64>,
    state: State,
    last_kept_us: i64,
    video_step_us: i64,
    last_dts: HashMap<Track, i64>,
    elapsed_us: i64,
    held: Vec<TrackPacket>,
}

impl Rebaser {
    pub fn new(has_video: bool) -> Self {
        Self {
            has_video,
            offset_us: None,
            state: State::Running,
            last_kept_us: 0,
            video_step_us: MIN_GAP_US,
            last_dts: HashMap::new(),
            elapsed_us: 0,
            held: Vec::new(),
        }
    }

    pub fn pause(&mut self) {
        if self.state == State::Running {
            self.state = State::Paused;
        }
    }

    pub fn resume(&mut self) {
        if self.state == State::Paused {
            self.state = State::Resuming;
        }
    }

    /// Media time covered so far on the output's timeline.
    pub fn elapsed_ms(&self) -> i64 {
        self.elapsed_us / MICROS_PER_MS
    }

    fn opens(&self, packet: &TrackPacket) -> bool {
        !self.has_video || packet.is_video_key()
    }

    /// The packets ready on the output's timeline after `packet` arrives: none while waiting for
    /// a keyframe, and the held ones stamped after it once it comes.
    pub fn rebase(&mut self, packet: TrackPacket) -> Vec<TrackPacket> {
        let raw = packet.micros();
        let opening = match (self.offset_us, self.state) {
            (_, State::Paused) => return Vec::new(),
            (None, _) if self.opens(&packet) => {
                self.offset_us = Some(raw);
                true
            }
            (Some(offset), State::Resuming) if self.opens(&packet) => {
                self.offset_us = Some(offset + raw - self.last_kept_us - self.video_step_us);
                self.state = State::Running;
                true
            }
            (None, _) | (Some(_), State::Resuming) => {
                if self.held.len() < MAX_HELD {
                    self.held.push(packet);
                }
                return Vec::new();
            }
            (Some(_), State::Running) => false,
        };
        let queue = if opening {
            let start = raw;
            let mut held: Vec<TrackPacket> = std::mem::take(&mut self.held)
                .into_iter()
                .filter(|p| p.micros() >= start)
                .collect();
            held.insert(0, packet);
            held
        } else {
            vec![packet]
        };
        queue.into_iter().filter_map(|p| self.shift(&p)).collect()
    }

    fn shift(&mut self, packet: &TrackPacket) -> Option<TrackPacket> {
        let raw = packet.micros();
        let offset = self.offset_us?;
        if raw < offset {
            return None;
        }
        let shifted = packet.shifted(offset);
        let key = shifted.packet.dts().or(shifted.packet.pts()).unwrap_or(0);
        if self
            .last_dts
            .get(&packet.track)
            .is_some_and(|last| key <= *last)
        {
            return None;
        }
        self.last_dts.insert(packet.track, key);
        if packet.track == Track::Video {
            let shifted = raw - offset;
            let previous = self.last_kept_us - offset;
            if shifted > previous {
                self.video_step_us = (shifted - previous).max(MIN_GAP_US);
            }
            self.last_kept_us = raw;
        } else if !self.has_video {
            self.last_kept_us = raw;
        }
        self.elapsed_us = self.elapsed_us.max(raw - offset);
        Some(shifted)
    }
}
