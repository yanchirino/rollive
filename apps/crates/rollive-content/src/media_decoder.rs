use std::collections::VecDeque;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use ffmpeg_next::format::context::Input;
use ffmpeg_next::{Dictionary, Rational, codec, decoder, frame, media};
use rollive_media::encoded_alpha;
use rollive_media::units::MICROS_PER_MS;
use rollive_scene::{MediaInput, MediaSettings, NORMAL_SPEED_PERCENT};

use crate::audio_resampler::AudioResampler;
use crate::decoded::Decoded;
use crate::error::ContentError;
use crate::hw_decode::HwDecode;
use crate::input_format::find_input_format;
use crate::playback_ms::playback_ms;
use crate::video_context::video_context;
use crate::video_converter::VideoConverter;

const BYTES_PER_MB: u32 = 1024 * 1024;
const BUFFER_SIZE: &str = "buffer_size";
const OPTION_SEPARATOR: char = '=';

struct VideoTrack {
    stream: usize,
    time_base: Rational,
    decoder: decoder::Video,
    converter: VideoConverter,
    hw: Option<HwDecode>,
}

struct AudioTrack {
    stream: usize,
    time_base: Rational,
    decoder: decoder::Audio,
    resampler: AudioResampler,
}

/// Demuxes a media input once and decodes its best video and audio streams in file order, each
/// step stamped on one timeline that starts at zero and runs at the playback speed.
#[allow(missing_debug_implementations, reason = "libav contexts are not Debug")]
pub struct MediaDecoder {
    input: Input,
    video: Option<VideoTrack>,
    audio: Option<AudioTrack>,
    ready: VecDeque<Decoded>,
    start_us: i64,
    speed_percent: u32,
    linear_alpha: bool,
    seekable: bool,
    ended: bool,
}

impl MediaDecoder {
    /// Opens `settings`' input; `stop` aborts a network read that hangs.
    pub fn open(settings: &MediaSettings, stop: Arc<AtomicBool>) -> Result<Self, ContentError> {
        ffmpeg_next::init()?;
        let (input, seekable) = match &settings.input {
            MediaInput::LocalFile { path } => (ffmpeg_next::format::input(Path::new(path))?, true),
            MediaInput::Network {
                url,
                format,
                buffering_mb,
                seekable,
                ffmpeg_options,
                ..
            } => (
                open_network(url, format, *buffering_mb, ffmpeg_options, stop)?,
                *seekable,
            ),
        };
        let video = input
            .streams()
            .best(media::Type::Video)
            .map(|stream| open_video(&stream, settings))
            .transpose()?;
        let audio = input
            .streams()
            .best(media::Type::Audio)
            .map(|stream| -> Result<AudioTrack, ContentError> {
                let context = codec::context::Context::from_parameters(stream.parameters())?;
                Ok(AudioTrack {
                    stream: stream.index(),
                    time_base: stream.time_base(),
                    decoder: context.decoder().audio()?,
                    resampler: AudioResampler::new(settings.effective_speed_percent()),
                })
            })
            .transpose()?;
        if video.is_none() && audio.is_none() {
            return Err(ContentError::NoMedia);
        }
        let start_us = [
            video.as_ref().map(|v| v.stream),
            audio.as_ref().map(|a| a.stream),
        ]
        .into_iter()
        .flatten()
        .filter_map(|index| input.stream(index))
        .filter(|stream| stream.start_time() != ffmpeg_next::ffi::AV_NOPTS_VALUE)
        .map(|stream| {
            playback_ms(
                Some(stream.start_time()),
                stream.time_base(),
                0,
                i64::from(NORMAL_SPEED_PERCENT),
            ) * MICROS_PER_MS
        })
        .min()
        .unwrap_or(0);
        Ok(Self {
            input,
            video,
            audio,
            ready: VecDeque::new(),
            start_us,
            speed_percent: settings.effective_speed_percent(),
            linear_alpha: settings.linear_alpha,
            seekable,
            ended: false,
        })
    }

    pub fn has_video(&self) -> bool {
        self.video.is_some()
    }

    pub fn has_audio(&self) -> bool {
        self.audio.is_some()
    }

    pub fn is_seekable(&self) -> bool {
        self.seekable
    }

    /// Length at the playback speed, when the input declares one.
    pub fn duration_ms(&self) -> Option<u64> {
        let media_ms = self.input.duration() / MICROS_PER_MS;
        u64::try_from(media_ms * i64::from(NORMAL_SPEED_PERCENT) / self.speed())
            .ok()
            .filter(|ms| *ms > 0)
    }

    /// The next decoded step; `None` once the input has nothing more.
    pub fn next_step(&mut self) -> Option<Decoded> {
        loop {
            if let Some(step) = self.ready.pop_front() {
                return Some(step);
            }
            if self.ended {
                return None;
            }
            self.read_packet();
        }
    }

    /// Jumps to `ms` on the playback timeline; decoding resumes at the keyframe before it.
    pub fn seek(&mut self, ms: u64) -> Result<(), ContentError> {
        if !self.seekable {
            return Err(ContentError::NotSeekable);
        }
        let media_us = i64::try_from(ms)
            .unwrap_or(i64::MAX)
            .saturating_mul(MICROS_PER_MS)
            * self.speed()
            / i64::from(NORMAL_SPEED_PERCENT);
        let target = self.start_us.saturating_add(media_us);
        self.input.seek(target, ..target.saturating_add(1))?;
        if let Some(video) = self.video.as_mut() {
            video.decoder.flush();
        }
        if let Some(audio) = self.audio.as_mut() {
            audio.decoder.flush();
        }
        self.ready.clear();
        self.ended = false;
        Ok(())
    }

    fn speed(&self) -> i64 {
        i64::from(self.speed_percent.max(1))
    }

    fn read_packet(&mut self) {
        let Some((stream, packet)) = self.input.packets().next() else {
            if let Some(video) = self.video.as_mut() {
                let _ = video.decoder.send_eof();
            }
            if let Some(audio) = self.audio.as_mut() {
                let _ = audio.decoder.send_eof();
            }
            self.drain();
            self.ended = true;
            return;
        };
        let index = stream.index();
        if let Some(video) = self.video.as_mut().filter(|v| v.stream == index) {
            let _ = video.decoder.send_packet(&packet);
        } else if let Some(audio) = self.audio.as_mut().filter(|a| a.stream == index) {
            let _ = audio.decoder.send_packet(&packet);
        }
        self.drain();
    }

    fn drain(&mut self) {
        let (start_us, speed, linear_alpha) = (self.start_us, self.speed(), self.linear_alpha);
        if let Some(video) = self.video.as_mut() {
            let mut decoded = frame::Video::empty();
            while video.decoder.receive_frame(&mut decoded).is_ok() {
                let picture = std::mem::replace(&mut decoded, frame::Video::empty());
                let Some(picture) = (match video.hw.as_ref() {
                    Some(hw) => hw.download(picture),
                    None => Some(picture),
                }) else {
                    continue;
                };
                let at_ms = playback_ms(picture.timestamp(), video.time_base, start_us, speed);
                if let Some(mut frame) = video.converter.convert(&picture) {
                    if !linear_alpha {
                        encoded_alpha(&mut frame.rgba);
                    }
                    self.ready.push_back(Decoded::Video { at_ms, frame });
                }
            }
        }
        if let Some(audio) = self.audio.as_mut() {
            let mut decoded = frame::Audio::empty();
            while audio.decoder.receive_frame(&mut decoded).is_ok() {
                let at_ms = playback_ms(decoded.timestamp(), audio.time_base, start_us, speed);
                let samples = audio.resampler.convert(&decoded);
                if !samples.is_empty() {
                    self.ready.push_back(Decoded::Audio { at_ms, samples });
                }
            }
        }
    }
}

fn open_video(
    stream: &ffmpeg_next::format::stream::Stream,
    settings: &MediaSettings,
) -> Result<VideoTrack, ContentError> {
    let parameters = stream.parameters();
    let mut context = video_context(&parameters)?;
    let hw = if settings.hw_decode {
        decoder::find(parameters.id()).and_then(|codec| HwDecode::attach(&mut context, codec))
    } else {
        None
    };
    Ok(VideoTrack {
        stream: stream.index(),
        time_base: stream.time_base(),
        decoder: context.decoder().video()?,
        converter: VideoConverter::new(settings.color_range),
        hw,
    })
}

fn open_network(
    url: &str,
    format: &str,
    buffering_mb: u32,
    options: &str,
    stop: Arc<AtomicBool>,
) -> Result<Input, ContentError> {
    let mut dictionary = Dictionary::new();
    if buffering_mb > 0 {
        dictionary.set(BUFFER_SIZE, &(buffering_mb * BYTES_PER_MB).to_string());
    }
    for (key, value) in options
        .split_whitespace()
        .filter_map(|pair| pair.split_once(OPTION_SEPARATOR))
    {
        dictionary.set(key, value);
    }
    if format.is_empty() {
        return Ok(ffmpeg_next::format::input_with_interrupt_and_dictionary(
            url,
            move || stop.load(Ordering::Relaxed),
            dictionary,
        )?);
    }
    let demuxer = find_input_format(format).ok_or(ContentError::UnknownFormat)?;
    Ok(ffmpeg_next::format::open_with(
        url,
        &ffmpeg_next::format::format::Format::Input(demuxer),
        dictionary,
    )?
    .input())
}
