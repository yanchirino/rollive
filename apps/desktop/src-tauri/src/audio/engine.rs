use std::borrow::Cow;
use std::collections::HashMap;
use std::thread;
use std::time::{Duration, Instant};

use rollive_audio::TICK_FRAMES;
use rollive_media::AudioBlock;
use rollive_media::units::AUDIO_RATE;
use rollive_output::EncoderPool;
use rollive_scene::SourceId;
use rollive_setup::{AppPrefs, PeakMeter, Setup, TRACK_COUNT};
use tauri::{AppHandle, Emitter, Manager};

use super::bus::bus;
use super::chains::Chains;
use super::filter_monitors::FilterMonitors;
use super::inputs::Inputs;
use super::intake::Intake;
use super::meter::{input_targets, level};
use super::monitor::Monitor;
use super::monitor_echo::monitor_echo;
use super::on_air::on_air;
use super::routing::{on_monitor, on_output_track};
use super::talk_handle::TalkHandle;
use super::with_stinger::with_stinger;
use crate::encoding::CHANNELS;
use crate::guests::{GuestHub, guest_sources, mix_for};
use crate::media::MediaHub;
use crate::preview::PreviewHandle;
use crate::recording::RecordingHandle;
use crate::setups::SetupFeed;
use crate::shared::AppEvent;

const METER_INTERVAL: Duration = Duration::from_millis(33);
#[allow(clippy::cast_possible_wrap, reason = "a tick is 1024 frames")]
const TICK: i64 = TICK_FRAMES as i64;
/// After a stall longer than this the clock skips ahead instead of mixing every missed tick.
const MAX_CATCH_UP: i64 = AUDIO_RATE as i64;

#[allow(missing_debug_implementations, reason = "holds libav resamplers")]
struct Engine {
    app: AppHandle,
    recording: RecordingHandle,
    pool: EncoderPool,
    guests: GuestHub,
    talk: TalkHandle,
    clock: Instant,
    next_tick: i64,
    inputs: Inputs,
    intake: Intake,
    chains: Chains,
    monitor: Monitor,
    filter_monitors: FilterMonitors,
    media: MediaHub,
    metered: HashMap<SourceId, Vec<f32>>,
    metered_at: Instant,
}

/// Opens the setup's audio sources, mixes them tick by tick into the outputs and streams levels to
/// the webview.
pub fn start(
    app: AppHandle,
    recording: RecordingHandle,
    pool: EncoderPool,
    guests: GuestHub,
    talk: TalkHandle,
    media: MediaHub,
) {
    thread::spawn(move || {
        rollive_realtime::raise_audio_thread_priority();
        let now = Instant::now();
        let mut engine = Engine {
            app,
            recording,
            pool,
            guests,
            talk,
            clock: now,
            next_tick: TICK,
            inputs: Inputs::default(),
            intake: Intake::new(AUDIO_RATE),
            chains: Chains::default(),
            monitor: Monitor::default(),
            filter_monitors: FilterMonitors::default(),
            media,
            metered: HashMap::new(),
            metered_at: now,
        };
        loop {
            engine.run_once();
        }
    });
}

impl Engine {
    fn at(&self, frame: i64) -> Instant {
        let nanos =
            u64::try_from(frame.max(0)).unwrap_or(0) * 1_000_000_000 / u64::from(AUDIO_RATE);
        self.clock + Duration::from_nanos(nanos)
    }

    fn now(&self) -> i64 {
        let nanos = self.clock.elapsed().as_nanos() * u128::from(AUDIO_RATE) / 1_000_000_000;
        i64::try_from(nanos).unwrap_or(i64::MAX)
    }

    fn run_once(&mut self) {
        thread::sleep(
            self.at(self.next_tick)
                .saturating_duration_since(Instant::now()),
        );
        let (setup, prefs) = self.app.state::<SetupFeed>().snapshot();
        let now = self.now();
        if now - self.next_tick > MAX_CATCH_UP {
            self.next_tick = now - now % TICK;
        }
        let Some(setup) = setup else {
            self.inputs.sync(&[]);
            self.monitor.sync(&prefs.monitor_device, false);
            self.filter_monitors.clear();
            self.next_tick = now - now % TICK + TICK;
            return;
        };
        let preview = self.app.state::<PreviewHandle>();
        let transition = preview.transition().transition_audio();
        let gains = on_air(&setup, transition.as_ref());
        let heard: Vec<SourceId> = gains.iter().map(|(id, _)| *id).collect();
        self.inputs.sync(&input_targets(&setup, &heard));
        let mut blocks = self.inputs.drain();
        blocks.extend(capture_audio(&self.app, &heard));
        blocks.extend(self.media.audio(&heard, Instant::now()));
        blocks.extend(page_audio(&self.app, &heard));
        let stinger = transition.and_then(|t| t.stinger);
        let stinger_samples = preview.transition().take_stinger_audio();
        if let Some((id, _)) = stinger {
            blocks.push((
                id,
                AudioBlock {
                    samples: stinger_samples,
                    channels: CHANNELS,
                    sample_rate: AUDIO_RATE,
                },
            ));
        }
        let setup = with_stinger(&setup, stinger);
        for (id, guest) in guest_sources(&setup.scenes, &self.guests.room()) {
            blocks.push((
                id,
                AudioBlock {
                    samples: self.guests.media().take_audio(guest),
                    channels: CHANNELS,
                    sample_rate: AUDIO_RATE,
                },
            ));
        }
        self.intake.push(&blocks, &setup, now);
        while self.next_tick <= now {
            let raw = self.intake.tick(self.next_tick);
            let setup = self.pushed(&setup, self.at(self.next_tick));
            self.mix_tick(&raw, &setup, &prefs, &gains);
            self.next_tick += TICK;
        }
        self.emit_levels(setup.audio.options.peak_meter == PeakMeter::TruePeak);
    }

    /// The setup with every source its push keys silence at `now` muted.
    fn pushed<'a>(&self, setup: &'a Setup, now: Instant) -> Cow<'a, Setup> {
        let silenced: Vec<SourceId> = setup
            .scenes
            .sources
            .iter()
            .map(|s| s.id)
            .filter(|id| self.talk.silenced(*id, &setup.audio.source(*id), now))
            .collect();
        if silenced.is_empty() {
            return Cow::Borrowed(setup);
        }
        let mut setup = setup.clone();
        for id in silenced {
            setup.audio.sources.entry(id).or_default().muted = true;
        }
        Cow::Owned(setup)
    }

    fn mix_tick(
        &mut self,
        raw: &[(SourceId, Vec<f32>)],
        setup: &Setup,
        prefs: &AppPrefs,
        gains: &[(SourceId, f32)],
    ) {
        let mut processed = self.chains.process(raw, setup, AUDIO_RATE);
        self.filter_monitors.play(self.chains.taps(), AUDIO_RATE);
        for (id, samples) in &mut processed {
            if let Some((_, gain)) = gains.iter().find(|(source, _)| source == id) {
                for sample in samples.iter_mut() {
                    *sample *= gain.min(1.0);
                }
            }
        }
        let audio = &setup.audio;
        let bound = guest_sources(&setup.scenes, &self.guests.room());
        for guest in self.guests.media().guests() {
            let mix_minus = self.guests.options(guest).mix_minus;
            let mix = mix_for(guest, mix_minus, &processed, &bound, setup);
            self.guests.media().mix_minus(guest, mix);
        }
        let monitored = |id| on_monitor(audio, id);
        self.monitor.sync(
            &prefs.monitor_device,
            processed.iter().any(|(id, _)| monitored(*id)),
        );
        self.monitor.play(&bus(&processed, monitored), AUDIO_RATE);
        let echo = monitor_echo(setup, &prefs.monitor_device);
        let track = |track: usize| bus(&processed, |id| on_output_track(audio, &echo, id, track));
        if self.pool.is_active() {
            let tracks: Vec<Vec<f32>> = (0..TRACK_COUNT).map(track).collect();
            self.pool.push_audio(&tracks);
        }
        if self.recording.is_active() && self.recording.has_iso() {
            let skipped = |id: &SourceId| {
                bound
                    .iter()
                    .any(|(s, g)| s == id && !self.guests.options(*g).iso)
            };
            for (id, block) in raw.iter().filter(|(id, _)| !skipped(id)) {
                if let Ok(source) = setup.scenes.source(*id) {
                    self.recording
                        .push_iso_audio(*id, &source.name, block.clone());
                }
            }
        }
        for (id, samples) in processed {
            self.metered.entry(id).or_default().extend(samples);
        }
    }

    fn emit_levels(&mut self, true_peak: bool) {
        if self.metered_at.elapsed() < METER_INTERVAL {
            return;
        }
        self.metered_at = Instant::now();
        let input = self.chains.take_input_peaks();
        let levels: Vec<_> = self
            .metered
            .drain()
            .map(|(id, s)| {
                level(
                    id,
                    &s,
                    input.get(&id).copied().unwrap_or_default(),
                    true_peak,
                )
            })
            .collect();
        let _ = self.app.emit(AppEvent::AudioLevels.name(), levels);
    }
}

/// Sound of the browser pages heard that send it through the mixer.
fn page_audio(app: &AppHandle, heard: &[SourceId]) -> Vec<(SourceId, AudioBlock)> {
    app.state::<crate::browser::BrowserHub>()
        .audio()
        .into_iter()
        .filter(|(id, _)| heard.contains(id))
        .collect()
}

/// Sound of the screen, window, application and camera captures heard.
fn capture_audio(app: &AppHandle, heard: &[SourceId]) -> Vec<(SourceId, AudioBlock)> {
    let preview = app.state::<PreviewHandle>();
    heard
        .iter()
        .filter_map(|id| Some((*id, preview.capture_audio(*id)?.drain())))
        .collect()
}
