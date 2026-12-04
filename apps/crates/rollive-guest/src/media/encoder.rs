use std::time::{Duration, Instant};

use ffmpeg_next::format::{Pixel, Sample};
use ffmpeg_next::software::scaling;
use ffmpeg_next::{ChannelLayout, Dictionary, Packet, Rational, codec, encoder, frame};
use rollive_media::Frame;
use rollive_media::units::{AUDIO_RATE, BYTES_PER_PIXEL, STEREO};

/// 20 ms, the Opus frame size browsers expect.
const OPUS_SAMPLES: usize = 960;
const OPUS_FRAME: Duration = Duration::from_millis(20);
const OPUS_KBPS: usize = 64;
/// The size guests receive the program at.
pub const FEED_SIZE: (u32, u32) = (640, 360);
const FEED_FPS: i32 = 30;
const FEED_KBPS: usize = 800;
const KBPS: usize = 1000;
/// Timestamps in milliseconds, so they follow the wall clock whatever rate frames arrive at.
const FEED_TIME_BASE: Rational = Rational(1, 1000);

/// Mix-minus audio for one guest as 20 ms Opus packets.
#[allow(missing_debug_implementations, reason = "libav contexts are not Debug")]
pub struct OpusEncoder {
    encoder: encoder::Audio,
    format: Sample,
    pending: Vec<f32>,
}

impl OpusEncoder {
    pub fn new() -> Result<Self, ffmpeg_next::Error> {
        ffmpeg_next::init()?;
        let codec = encoder::find_by_name("libopus").ok_or(ffmpeg_next::Error::EncoderNotFound)?;
        let format = codec
            .audio()?
            .formats()
            .and_then(|mut formats| formats.find(|f| matches!(f, Sample::F32(_))))
            .ok_or(ffmpeg_next::Error::EncoderNotFound)?;
        let mut audio = codec::context::Context::new_with_codec(codec)
            .encoder()
            .audio()?;
        audio.set_rate(i32::try_from(AUDIO_RATE).unwrap_or(i32::MAX));
        audio.set_channel_layout(ChannelLayout::STEREO);
        audio.set_format(format);
        audio.set_bit_rate(OPUS_KBPS * KBPS);
        audio.set_time_base(Rational(1, i32::try_from(AUDIO_RATE).unwrap_or(i32::MAX)));
        let encoder = audio.open_as(codec)?;
        Ok(Self {
            encoder,
            format,
            pending: Vec::new(),
        })
    }

    /// Interleaved stereo f32 at 48 kHz in; whole Opus packets out with their duration.
    pub fn encode(&mut self, samples: &[f32]) -> Vec<(Vec<u8>, Duration)> {
        self.pending.extend_from_slice(samples);
        let mut packets = Vec::new();
        while self.pending.len() >= OPUS_SAMPLES * STEREO {
            let chunk: Vec<f32> = self.pending.drain(..OPUS_SAMPLES * STEREO).collect();
            let mut frame = frame::Audio::new(self.format, OPUS_SAMPLES, ChannelLayout::STEREO);
            frame.set_rate(AUDIO_RATE);
            fill(&mut frame, &chunk, self.format);
            if self.encoder.send_frame(&frame).is_ok() {
                let mut packet = Packet::empty();
                while self.encoder.receive_packet(&mut packet).is_ok() {
                    packets.push((packet.data().unwrap_or_default().to_vec(), OPUS_FRAME));
                }
            }
        }
        packets
    }
}

/// Writes interleaved samples into a frame of the encoder's (packed or planar) format.
fn fill(frame: &mut frame::Audio, interleaved: &[f32], format: Sample) {
    if format.is_planar() {
        for channel in 0..STEREO {
            let plane = frame.plane_mut::<f32>(channel);
            for (i, value) in plane.iter_mut().enumerate() {
                *value = interleaved[i * STEREO + channel];
            }
        }
    } else {
        let bytes: Vec<u8> = interleaved.iter().flat_map(|v| v.to_ne_bytes()).collect();
        frame.data_mut(0)[..bytes.len()].copy_from_slice(&bytes);
    }
}

/// The program, scaled down and encoded as VP8, so a guest can see what goes out.
#[allow(missing_debug_implementations, reason = "libav contexts are not Debug")]
pub struct FeedEncoder {
    encoder: encoder::Video,
    scaler: Option<(scaling::Context, (u32, u32))>,
    started: Instant,
    last: Option<Instant>,
}

impl FeedEncoder {
    pub fn new() -> Result<Self, ffmpeg_next::Error> {
        ffmpeg_next::init()?;
        let codec = encoder::find_by_name("libvpx").ok_or(ffmpeg_next::Error::EncoderNotFound)?;
        let mut video = codec::context::Context::new_with_codec(codec)
            .encoder()
            .video()?;
        video.set_width(FEED_SIZE.0);
        video.set_height(FEED_SIZE.1);
        video.set_format(Pixel::YUV420P);
        video.set_time_base(FEED_TIME_BASE);
        video.set_frame_rate(Some(Rational(FEED_FPS, 1)));
        video.set_bit_rate(FEED_KBPS * KBPS);
        video.set_gop(u32::try_from(FEED_FPS).unwrap_or(u32::MAX) * 2);
        let mut options = Dictionary::new();
        options.set("deadline", "realtime");
        options.set("cpu-used", "8");
        // libvpx otherwise holds frames back to look ahead, which the guest sees as delay.
        options.set("lag-in-frames", "0");
        let encoder = video.open_with(options)?;
        Ok(Self {
            encoder,
            scaler: None,
            started: Instant::now(),
            last: None,
        })
    }

    pub fn encode(&mut self, program: &Frame) -> Vec<(Vec<u8>, Duration)> {
        self.encode_at(program, Instant::now())
    }

    /// Encodes `program` shown at `now`; frames closer than the feed rate are dropped, and each
    /// packet lasts as long as really passed since the previous one.
    pub fn encode_at(&mut self, program: &Frame, now: Instant) -> Vec<(Vec<u8>, Duration)> {
        let frame_time = Duration::from_secs(1) / u32::try_from(FEED_FPS).unwrap_or(1);
        let elapsed = self
            .last
            .map_or(frame_time, |last| now.saturating_duration_since(last));
        // A little slack so render jitter around the feed rate does not halve it.
        if elapsed < frame_time * 3 / 4 {
            return Vec::new();
        }
        let shape = (program.width, program.height);
        if self
            .scaler
            .as_ref()
            .is_none_or(|(_, current)| *current != shape)
        {
            let Ok(scaler) = scaling::Context::get(
                Pixel::RGBA,
                shape.0,
                shape.1,
                Pixel::YUV420P,
                FEED_SIZE.0,
                FEED_SIZE.1,
                scaling::Flags::BILINEAR,
            ) else {
                return Vec::new();
            };
            self.scaler = Some((scaler, shape));
        }
        let Some((scaler, _)) = self.scaler.as_mut() else {
            return Vec::new();
        };
        let mut source = frame::Video::new(Pixel::RGBA, shape.0, shape.1);
        let stride = source.stride(0);
        let row = shape.0 as usize * BYTES_PER_PIXEL;
        for (y, line) in program.rgba.chunks(row).enumerate().take(shape.1 as usize) {
            source.data_mut(0)[y * stride..y * stride + row].copy_from_slice(line);
        }
        let mut yuv = frame::Video::empty();
        if scaler.run(&source, &mut yuv).is_err() {
            return Vec::new();
        }
        let pts = now.saturating_duration_since(self.started).as_millis();
        yuv.set_pts(Some(i64::try_from(pts).unwrap_or(i64::MAX)));
        self.last = Some(now);
        let mut packets = Vec::new();
        if self.encoder.send_frame(&yuv).is_ok() {
            let mut packet = Packet::empty();
            while self.encoder.receive_packet(&mut packet).is_ok() {
                packets.push((packet.data().unwrap_or_default().to_vec(), elapsed));
            }
        }
        packets
    }
}
