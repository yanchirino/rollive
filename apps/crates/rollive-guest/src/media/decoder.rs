use ffmpeg_next::{Packet, codec, decoder, frame};
use rollive_content::{StereoResampler, VideoConverter};
use rollive_media::Frame;
use rollive_media::units::AUDIO_RATE;

use super::peer_event::VideoCodec;

fn codec_id(codec: VideoCodec) -> codec::Id {
    match codec {
        VideoCodec::Vp8 => codec::Id::VP8,
        VideoCodec::Vp9 => codec::Id::VP9,
        VideoCodec::H264 => codec::Id::H264,
    }
}

/// Turns a guest's encoded video into RGBA frames for the compositor.
#[allow(missing_debug_implementations, reason = "libav contexts are not Debug")]
pub struct VideoDecoder {
    decoder: decoder::Video,
    converter: VideoConverter,
    /// The largest picture seen; the browser lowers its resolution while it probes the network,
    /// and the guest's source must keep its size through that.
    size: (u32, u32),
}

impl VideoDecoder {
    pub fn new(codec: VideoCodec) -> Result<Self, ffmpeg_next::Error> {
        ffmpeg_next::init()?;
        let found = decoder::find(codec_id(codec)).ok_or(ffmpeg_next::Error::DecoderNotFound)?;
        let decoder = codec::context::Context::new_with_codec(found)
            .decoder()
            .video()?;
        Ok(Self {
            decoder,
            converter: VideoConverter::default(),
            size: (0, 0),
        })
    }

    /// The newest frame the packet completed, if any; corrupt packets are skipped.
    pub fn decode(&mut self, data: &[u8]) -> Option<Frame> {
        self.decoder.send_packet(&Packet::copy(data)).ok()?;
        let mut decoded = frame::Video::empty();
        let mut latest = None;
        while self.decoder.receive_frame(&mut decoded).is_ok() {
            let (width, height) = (decoded.width(), decoded.height());
            if width * height > self.size.0 * self.size.1 || !same_shape(self.size, (width, height))
            {
                self.size = (width, height);
            }
            latest = self.converter.convert_to(&decoded, self.size);
        }
        latest
    }
}

/// Whether two sizes share an aspect ratio, within the rounding of a downscale.
fn same_shape(a: (u32, u32), b: (u32, u32)) -> bool {
    let (a, b) = (
        (u64::from(a.0) * u64::from(b.1)),
        (u64::from(b.0) * u64::from(a.1)),
    );
    a.abs_diff(b) * 50 <= a.max(b)
}

/// Turns a guest's Opus packets into interleaved stereo f32 at the studio rate.
#[allow(missing_debug_implementations, reason = "libav contexts are not Debug")]
pub struct AudioDecoder {
    decoder: decoder::Audio,
    resampler: StereoResampler,
}

impl AudioDecoder {
    pub fn new() -> Result<Self, ffmpeg_next::Error> {
        ffmpeg_next::init()?;
        let found = decoder::find(codec::Id::OPUS).ok_or(ffmpeg_next::Error::DecoderNotFound)?;
        let decoder = codec::context::Context::new_with_codec(found)
            .decoder()
            .audio()?;
        Ok(Self {
            decoder,
            resampler: StereoResampler::default(),
        })
    }

    pub fn decode(&mut self, data: &[u8]) -> Vec<f32> {
        let mut samples = Vec::new();
        if self.decoder.send_packet(&Packet::copy(data)).is_err() {
            return samples;
        }
        let mut decoded = frame::Audio::empty();
        while self.decoder.receive_frame(&mut decoded).is_ok() {
            samples.extend(self.resampler.convert(&mut decoded, AUDIO_RATE));
        }
        samples
    }
}
