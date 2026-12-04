use ffmpeg_next::{ChannelLayout, Packet, Rational, codec, encoder, frame};

use super::audio_encoder_settings::AudioEncoderSettings;
use crate::encoded_packet::EncodedPacket;
use crate::error::OutputError;
use crate::libav::init_libav;
use crate::nal_priority::NalPriority;
use crate::stream_spec::StreamSpec;
use crate::track::Track;

const KBPS: usize = 1000;
const SAMPLE_BYTES: usize = size_of::<f32>();

/// One audio encoder; samples are interleaved f32 at the configured rate and channels.
#[allow(missing_debug_implementations, reason = "libav contexts are not Debug")]
pub(crate) struct AudioEncoder {
    encoder: encoder::Audio,
    settings: AudioEncoderSettings,
    pts: i64,
    pending: Vec<f32>,
}

impl AudioEncoder {
    pub fn open(settings: AudioEncoderSettings) -> Result<Self, OutputError> {
        init_libav()?;
        if settings.channels == 0 || settings.sample_rate == 0 {
            return Err(OutputError::NoEncoder);
        }
        let codec = encoder::find(settings.codec.id()).ok_or(OutputError::NoEncoder)?;
        let mut audio = codec::context::Context::new_with_codec(codec)
            .encoder()
            .audio()?;
        audio.set_rate(rate(settings));
        audio.set_channel_layout(layout(settings.channels));
        audio.set_format(settings.codec.sample_format());
        audio.set_bit_rate(settings.kbps as usize * KBPS);
        audio.set_time_base(Rational(1, rate(settings)));
        audio.set_flags(codec::Flags::GLOBAL_HEADER);
        Ok(Self {
            encoder: audio.open_as(codec)?,
            settings,
            pts: 0,
            pending: Vec::new(),
        })
    }

    /// Places the next sample at `sample` on the shared timeline.
    pub fn start_at(&mut self, sample: i64) {
        self.pts = sample;
    }

    pub fn time_base(&self) -> Rational {
        Rational(1, rate(self.settings))
    }

    pub fn spec(&self) -> StreamSpec {
        StreamSpec {
            track: Track::Audio(0),
            parameters: (&self.encoder).into(),
            time_base: self.time_base(),
            title: None,
        }
    }

    /// Queues samples and returns whatever full frames are ready.
    pub fn encode(&mut self, samples: &[f32]) -> Result<Vec<EncodedPacket>, OutputError> {
        self.pending.extend_from_slice(samples);
        let frame_len = self.encoder.frame_size() as usize * usize::from(self.settings.channels);
        let mut packets = Vec::new();
        while frame_len > 0 && self.pending.len() >= frame_len {
            let chunk: Vec<f32> = self.pending.drain(..frame_len).collect();
            self.send(&chunk)?;
            packets.extend(self.drain());
        }
        Ok(packets)
    }

    pub fn flush(&mut self) -> Result<Vec<EncodedPacket>, OutputError> {
        self.encoder.send_eof()?;
        Ok(self.drain())
    }

    fn send(&mut self, interleaved: &[f32]) -> Result<(), OutputError> {
        let channels = usize::from(self.settings.channels);
        let samples = interleaved.len() / channels;
        let format = self.settings.codec.sample_format();
        let mut frame = frame::Audio::new(format, samples, layout(self.settings.channels));
        frame.set_rate(self.settings.sample_rate);
        if format.is_packed() {
            let bytes = frame.data_mut(0);
            let (samples, _) = bytes.as_chunks_mut::<SAMPLE_BYTES>();
            for (target, value) in samples.iter_mut().zip(interleaved) {
                *target = value.to_ne_bytes();
            }
        } else {
            for channel in 0..channels {
                let plane = frame.plane_mut::<f32>(channel);
                for (i, value) in plane.iter_mut().enumerate().take(samples) {
                    *value = interleaved[i * channels + channel];
                }
            }
        }
        frame.set_pts(Some(self.pts));
        self.pts += i64::try_from(samples).unwrap_or(i64::MAX);
        self.encoder.send_frame(&frame)?;
        Ok(())
    }

    fn drain(&mut self) -> Vec<EncodedPacket> {
        let mut packets = Vec::new();
        let mut packet = Packet::empty();
        let time_base = self.time_base();
        while self.encoder.receive_packet(&mut packet).is_ok() {
            packets.push(EncodedPacket {
                packet: std::mem::replace(&mut packet, Packet::empty()),
                time_base,
                priority: NalPriority::Highest,
            });
        }
        packets
    }
}

fn rate(settings: AudioEncoderSettings) -> i32 {
    i32::try_from(settings.sample_rate).unwrap_or(i32::MAX)
}

fn layout(channels: u16) -> ChannelLayout {
    ChannelLayout::default(i32::from(channels))
}
