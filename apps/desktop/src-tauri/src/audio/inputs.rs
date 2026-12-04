use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use std::time::Instant;

use rollive_capture::{AudioStream, CaptureError, start_audio_device, start_system_audio};
use rollive_media::AudioBlock;
use rollive_scene::SourceId;

use super::input_target::InputTarget;
use super::open_retry::OpenRetry;

type Opening = Receiver<Result<AudioStream, CaptureError>>;

/// One open capture per audio source; follows setup changes. Devices open on a helper thread so
/// a slow or missing one never holds up the mix, and one that fails waits longer each time.
#[derive(Debug, Default)]
pub struct Inputs {
    streams: HashMap<SourceId, (InputTarget, AudioStream)>,
    opening: HashMap<SourceId, (InputTarget, Opening)>,
    retries: HashMap<SourceId, (InputTarget, OpenRetry)>,
}

impl Inputs {
    pub fn sync(&mut self, targets: &[(SourceId, InputTarget)]) {
        self.sync_at(targets, Instant::now());
    }

    pub fn sync_at(&mut self, targets: &[(SourceId, InputTarget)], now: Instant) {
        let wanted = |id: &SourceId, open: &InputTarget| {
            targets.iter().any(|(t, target)| t == id && target == open)
        };
        self.streams.retain(|id, (open, _)| wanted(id, open));
        self.opening.retain(|id, (open, _)| wanted(id, open));
        self.retries.retain(|id, (open, _)| wanted(id, open));
        for (id, target) in targets {
            if self.streams.contains_key(id) {
                continue;
            }
            if let Some((_, opening)) = self.opening.get(id) {
                match opening.try_recv() {
                    Err(TryRecvError::Empty) => continue,
                    Ok(Ok(stream)) => {
                        self.streams.insert(*id, (target.clone(), stream));
                        self.retries.remove(id);
                    }
                    Ok(Err(_)) | Err(TryRecvError::Disconnected) => {
                        let (_, retry) = self
                            .retries
                            .entry(*id)
                            .or_insert_with(|| (target.clone(), OpenRetry::default()));
                        retry.failed(now);
                    }
                }
                self.opening.remove(id);
                continue;
            }
            if self.retry(*id).due(now) {
                self.opening
                    .insert(*id, (target.clone(), open(target.clone())));
            }
        }
    }

    pub fn is_open(&self, id: SourceId) -> bool {
        self.streams.contains_key(&id)
    }

    pub fn retry(&self, id: SourceId) -> OpenRetry {
        self.retries.get(&id).map_or_default(|(_, retry)| *retry)
    }

    pub fn drain(&self) -> Vec<(SourceId, AudioBlock)> {
        self.streams
            .iter()
            .map(|(id, (_, s))| (*id, s.drain()))
            .collect()
    }
}

fn open(target: InputTarget) -> Opening {
    let (opened, opening) = mpsc::channel();
    thread::spawn(move || {
        let stream = match target {
            InputTarget::Device {
                direction,
                id,
                channels,
            } => start_audio_device(direction, &id, channels),
            InputTarget::System(app) => start_system_audio(app.as_deref()),
        };
        let _ = opened.send(stream);
    });
    opening
}
