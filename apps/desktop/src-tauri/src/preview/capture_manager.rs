use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use std::time::Instant;

use rollive_capture::{AudioBuffer, CaptureError, VideoStream, VideoTarget, start};
use rollive_media::VideoFrame;
use rollive_scene::SourceId;

use super::capture_health::CaptureHealth;
use super::frame_handout::FrameHandout;

type Opening = Receiver<Result<VideoStream, CaptureError>>;

/// One capture per device, shared by every source showing it: opening the same camera twice
/// makes the second session fail or stall both. Opening and closing happen on helper threads
/// because macOS can take seconds to start a camera, which would freeze the render loop.
#[derive(Debug, Default)]
pub struct CaptureManager {
    streams: HashMap<VideoTarget, VideoStream>,
    opening: HashMap<VideoTarget, Opening>,
    health: CaptureHealth,
    sources: Vec<(SourceId, VideoTarget)>,
    handout: FrameHandout,
}

impl CaptureManager {
    pub fn sync(&mut self, needed: &[(SourceId, VideoTarget)], now: Instant) {
        self.sources = needed.to_vec();
        let wanted = |target: &VideoTarget| needed.iter().any(|(_, t)| t == target);
        let stale: Vec<VideoTarget> = self
            .streams
            .keys()
            .filter(|target| !wanted(target))
            .cloned()
            .collect();
        for target in stale {
            if let Some(stream) = self.streams.remove(&target) {
                thread::spawn(move || drop(stream));
            }
        }
        self.collect_failures(now);
        self.health.retain(wanted, now);
        self.collect_opened(now);
        for (_, target) in needed {
            let busy = self.streams.contains_key(target)
                || self.opening.contains_key(target)
                || !self.health.may_open(target);
            if !busy {
                let (done, opened) = mpsc::channel();
                let device = target.clone();
                thread::spawn(move || {
                    let _ = done.send(start(&device));
                });
                self.opening.insert(target.clone(), opened);
            }
        }
    }

    fn collect_opened(&mut self, now: Instant) {
        let mut settled = Vec::new();
        for (target, opened) in &self.opening {
            match opened.try_recv() {
                Ok(result) => settled.push((target.clone(), Some(result))),
                Err(TryRecvError::Disconnected) => settled.push((target.clone(), None)),
                Err(TryRecvError::Empty) => {}
            }
        }
        for (target, result) in settled {
            self.opening.remove(&target);
            let still_wanted = self.sources.iter().any(|(_, t)| *t == target);
            match result {
                Some(Ok(stream)) if still_wanted => {
                    self.streams.insert(target, stream);
                }
                Some(Ok(stream)) => {
                    thread::spawn(move || drop(stream));
                }
                _ => self.health.opening_failed(target, now),
            }
        }
    }

    /// Closes captures that stopped delivering; the reason decides whether they reopen on their own.
    fn collect_failures(&mut self, now: Instant) {
        let failed: Vec<_> = self
            .streams
            .iter()
            .filter_map(|(target, stream)| stream.failure().map(|f| (target.clone(), f)))
            .collect();
        for (target, failure) in failed {
            tracing::warn!(?target, ?failure, "capture stopped");
            if let Some(stream) = self.streams.remove(&target) {
                thread::spawn(move || drop(stream));
            }
            self.health.report(target, failure, now);
        }
    }

    /// Reopens the capture behind `source` if the system had stopped it.
    pub fn restart(&mut self, source: SourceId) {
        if let Some((_, target)) = self.sources.iter().find(|(id, _)| *id == source) {
            self.health.restart(target);
        }
    }

    /// The sound of every open capture that carries one, for each source showing it.
    pub fn audio_buffers(&self) -> Vec<(SourceId, AudioBuffer)> {
        self.sources
            .iter()
            .filter_map(|(id, target)| {
                let audio = self.streams.get(target)?.audio()?;
                Some((*id, audio.clone()))
            })
            .collect()
    }

    /// Sources whose capture the system stopped and waits for a restart.
    pub fn stopped(&self) -> Vec<SourceId> {
        self.sources
            .iter()
            .filter(|(_, target)| self.health.is_stopped(target))
            .map(|(id, _)| *id)
            .collect()
    }

    /// New frames since the last call for the sources `wanted` accepts; a device's frame is
    /// shared by every source showing it. A device no wanted source shows keeps its newest frame
    /// waiting in the capture.
    pub fn frames(
        &mut self,
        wanted: impl Fn(SourceId) -> bool,
    ) -> Vec<(SourceId, Arc<VideoFrame>)> {
        let sources = &self.sources;
        self.handout
            .retain(|id| sources.iter().any(|(source, _)| *source == id));
        let mut frames = Vec::new();
        for (target, stream) in &self.streams {
            let showing: Vec<SourceId> = sources
                .iter()
                .filter(|(_, t)| t == target)
                .map(|(id, _)| *id)
                .collect();
            if !showing.iter().any(|id| wanted(*id)) {
                continue;
            }
            let latest = stream.latest().map(Arc::new);
            frames.extend(self.handout.hand_out(&showing, latest.as_ref(), &wanted));
        }
        frames
    }
}
