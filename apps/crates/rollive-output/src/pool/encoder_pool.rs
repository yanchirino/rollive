use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use super::audio_input::AudioInput;
use super::audio_worker::AudioWorker;
use super::encoder_stats::EncoderStats;
use super::inbox::Inbox;
use super::keyed_picture::KeyedPicture;
use super::opened_encoders::OpenedEncoders;
use super::output_request::OutputRequest;
use super::subscriber::Subscriber;
use super::subscription::Subscription;
use super::video_worker::VideoWorker;
use crate::encoding::{AudioEncoderSettings, EncoderSettings, PictureKey};
use crate::error::OutputError;
use crate::lock::lock;
use crate::track::Track;

static NEXT_SUBSCRIBER: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Default)]
struct PoolState {
    video: HashMap<EncoderSettings, VideoWorker>,
    audio: HashMap<AudioEncoderSettings, AudioWorker>,
    /// Interleaved values each audio encoder skipped and still owes as silence.
    owed_silence: HashMap<AudioEncoderSettings, usize>,
    /// Frame index on the shared timeline, from the moment the first encoder opened.
    frames: i64,
    stats: EncoderStats,
}

impl PoolState {
    fn is_empty(&self) -> bool {
        self.video.is_empty() && self.audio.is_empty()
    }

    fn encoders(&self) -> usize {
        self.video.len() + self.audio.len()
    }
}

#[derive(Debug, Default)]
struct Shared {
    state: Mutex<PoolState>,
    /// Encoders running, readable on every render tick without the lock.
    encoders: AtomicUsize,
}

/// One encoder per distinct quality, shared by every output that asks for it. Outputs subscribe
/// and get packets in their own inbox; the last one to leave closes the encoder. Encoders open
/// outside the lock, so frames keep flowing to the others meanwhile. All encoders share one
/// timeline: video frames are numbered from the first encoder's start and audio encoders begin
/// at the sample matching the frame current when they join.
#[derive(Debug, Clone, Default)]
pub struct EncoderPool(Arc<Shared>);

impl EncoderPool {
    fn lock(&self) -> MutexGuard<'_, PoolState> {
        lock(&self.0.state)
    }

    fn publish(&self, state: &PoolState) {
        self.0.encoders.store(state.encoders(), Ordering::Release);
    }

    /// Whether any encoder is running, i.e. whether frames and audio should be pushed.
    pub fn is_active(&self) -> bool {
        self.0.encoders.load(Ordering::Acquire) > 0
    }

    pub fn video_encoders(&self) -> usize {
        self.lock().video.len()
    }

    pub fn audio_encoders(&self) -> usize {
        self.lock().audio.len()
    }

    pub fn stats(&self) -> EncoderStats {
        self.lock().stats
    }

    /// Opens or joins the encoders `request` names, sending their packets to `inbox`.
    pub fn subscribe<M: Send + 'static>(
        &self,
        request: &OutputRequest,
        inbox: &Inbox<M>,
    ) -> Result<Subscription, OutputError> {
        let mut opened = OpenedEncoders::default();
        let mut state = loop {
            self.open_missing(request, &mut opened)?;
            let state = self.lock();
            if opened.covers(&state.video, &state.audio, request) {
                break state;
            }
        };
        let id = NEXT_SUBSCRIBER.fetch_add(1, Ordering::Relaxed);
        let sink = inbox.sink();
        let mut subscription = Subscription::new(self.clone(), id, Arc::clone(&sink));
        let mut surplus = OpenedEncoders::default();
        if let Some(settings) = &request.video {
            if let Some(worker) = opened.video.take() {
                if state.video.contains_key(settings) {
                    surplus.video = Some(worker);
                } else {
                    state.video.insert(settings.clone(), worker);
                }
            }
            let worker = state
                .video
                .get_mut(settings)
                .ok_or(OutputError::NoEncoder)?;
            worker.refs += 1;
            lock(&worker.subscribers).push(Subscriber {
                id,
                sink: Arc::clone(&sink),
                track: Track::Video,
                awaiting_key: true,
            });
            subscription.add_video(
                settings.clone(),
                worker.spec.clone(),
                worker.fallback,
                &worker.control,
            );
        }
        for (settings, worker) in opened.audio {
            if state.audio.contains_key(&settings) {
                surplus.audio.push((settings, worker));
            } else {
                let start = start_sample(state.frames, settings, request.video.as_ref());
                worker.push(AudioInput::Start(start));
                state.audio.insert(settings, worker);
            }
        }
        for (index, settings) in request.audio.iter().enumerate() {
            let Some(worker) = state.audio.get_mut(settings) else {
                continue;
            };
            worker.refs += 1;
            lock(&worker.subscribers).push(Subscriber {
                id,
                sink: Arc::clone(&sink),
                track: Track::Audio(index),
                awaiting_key: false,
            });
            let mut spec = worker.spec.clone();
            spec.track = Track::Audio(index);
            subscription.add_audio(*settings, spec);
        }
        self.publish(&state);
        drop(state);
        drop(surplus);
        Ok(subscription)
    }

    /// Opens, without holding the lock, the encoders of `request` that neither the pool nor
    /// `opened` has right now.
    fn open_missing(
        &self,
        request: &OutputRequest,
        opened: &mut OpenedEncoders,
    ) -> Result<(), OutputError> {
        let (video, audio) = {
            let state = self.lock();
            let video = request
                .video
                .clone()
                .filter(|settings| opened.video.is_none() && !state.video.contains_key(settings));
            let audio: Vec<AudioEncoderSettings> = request
                .audio
                .iter()
                .filter(|settings| !state.audio.contains_key(settings))
                .copied()
                .collect();
            (video, audio)
        };
        if let Some(settings) = video {
            opened.video = Some(VideoWorker::start(settings)?);
        }
        for settings in audio {
            if !opened.has_audio(settings) {
                opened.audio.push((settings, AudioWorker::start(settings)?));
            }
        }
        Ok(())
    }

    /// Whether every video encoder reading `key` takes pictures as GPU-shareable surfaces.
    pub fn reads_surfaces(&self, key: PictureKey) -> bool {
        let state = self.lock();
        let mut readers = state
            .video
            .iter()
            .filter(|(settings, _)| settings.picture_key() == key)
            .peekable();
        readers.peek().is_some() && readers.all(|(_, worker)| worker.surfaces)
    }

    /// The distinct pictures the running video encoders read, one per key.
    pub fn picture_keys(&self) -> Vec<PictureKey> {
        let state = self.lock();
        let mut keys: Vec<PictureKey> = Vec::with_capacity(state.video.len());
        for key in state.video.keys().map(EncoderSettings::picture_key) {
            if !keys.contains(&key) {
                keys.push(key);
            }
        }
        keys
    }

    /// One frame on the shared timeline: each video encoder reads, in place, the picture of its
    /// key. An encoder whose key has no picture, or that is still busy with earlier frames,
    /// skips the frame and the skip is counted.
    pub fn push_video(&self, pictures: impl IntoIterator<Item = KeyedPicture>) {
        let mut state = self.lock();
        if state.video.is_empty() {
            return;
        }
        let pictures: Vec<KeyedPicture> = pictures.into_iter().collect();
        let pts = state.frames;
        state.frames += 1;
        state.stats.total_frames += 1;
        let skipped = state
            .video
            .iter()
            .filter(|(settings, worker)| {
                let key = settings.picture_key();
                pictures
                    .iter()
                    .find(|picture| picture.key == key)
                    .is_none_or(|picture| !worker.push((Arc::clone(&picture.picture), pts)))
            })
            .count();
        if skipped > 0 {
            state.stats.skipped_frames += 1;
        }
    }

    /// Counts a frame the render produced but could not hand over because the encoders still
    /// held every earlier one; it keeps its place in time.
    pub fn skip_video(&self) {
        self.push_video(None);
    }

    /// Advances the timeline over frames the render never produced, so later frames keep their
    /// place in time.
    pub fn skip_frames(&self, frames: u64) {
        let mut state = self.lock();
        if !state.is_empty() {
            state.frames += i64::try_from(frames).unwrap_or(0);
        }
    }

    /// One block of interleaved samples per mixed track, in track order. An encoder that is
    /// behind skips the block and gets the same length of silence once it catches up.
    pub fn push_audio(&self, tracks: &[Vec<f32>]) {
        let mut guard = self.lock();
        let PoolState {
            audio,
            owed_silence,
            ..
        } = &mut *guard;
        for (settings, worker) in audio.iter() {
            let Some(samples) = tracks.get(settings.track) else {
                continue;
            };
            let owed = owed_silence.entry(*settings).or_default();
            if *owed > 0 && worker.push(AudioInput::Silence(*owed)) {
                *owed = 0;
            }
            if *owed > 0 || !worker.push(AudioInput::Samples(Arc::new(samples.clone()))) {
                *owed += samples.len();
            }
        }
    }

    /// Drops `id` from the encoders it read; encoders nobody reads any more drain to it first and
    /// close.
    pub(super) fn unsubscribe(
        &self,
        id: u64,
        video: Option<&EncoderSettings>,
        audio: &[AudioEncoderSettings],
    ) {
        let mut closing_video = Vec::new();
        let mut closing_audio = Vec::new();
        {
            let mut state = self.lock();
            if let Some(settings) = video
                && let Some(worker) = state.video.get_mut(settings)
            {
                worker.refs = worker.refs.saturating_sub(1);
                if worker.refs == 0 {
                    closing_video.extend(state.video.remove(settings));
                } else {
                    lock(&worker.subscribers).retain(|s| s.id != id);
                }
            }
            for settings in audio {
                let Some(worker) = state.audio.get_mut(settings) else {
                    continue;
                };
                worker.refs = worker.refs.saturating_sub(1);
                if worker.refs == 0 {
                    closing_audio.extend(state.audio.remove(settings));
                    state.owed_silence.remove(settings);
                } else {
                    lock(&worker.subscribers).retain(|s| s.id != id);
                }
            }
            if state.is_empty() {
                state.frames = 0;
            }
            self.publish(&state);
        }
        drop(closing_video);
        drop(closing_audio);
    }
}

/// The audio sample that plays with video frame `frames`.
fn start_sample(frames: i64, audio: AudioEncoderSettings, video: Option<&EncoderSettings>) -> i64 {
    let Some(video) = video else {
        return 0;
    };
    let rate = video.rate.sanitized();
    let samples = i128::from(frames) * i128::from(rate.den) * i128::from(audio.sample_rate)
        / i128::from(rate.num);
    i64::try_from(samples).unwrap_or(0)
}
