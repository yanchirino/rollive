use ffmpeg_next::encoder;

use super::encoder_args::EncoderArgs;
use super::option_keys::{BITRATE, MAX_RATE};

const BITS_PER_KBIT: i64 = 1_000;

/// The rate fields an encoder opened with, scaled together when its bitrate changes so the
/// cap and buffer keep their proportion to the target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RateFields {
    configured_kbps: i64,
    has_target: bool,
    max_rate: i64,
    buffer: i32,
}

impl RateFields {
    pub fn read(encoder: &encoder::Video, args: &EncoderArgs, configured_kbps: u32) -> Self {
        #[allow(unsafe_code, reason = "plain field reads on an open context")]
        let (max_rate, buffer) = unsafe {
            let context = encoder.as_ptr();
            ((*context).rc_max_rate, (*context).rc_buffer_size)
        };
        Self {
            configured_kbps: i64::from(configured_kbps.max(1)),
            has_target: args.option(BITRATE).is_some(),
            max_rate,
            buffer,
        }
    }

    /// Whether the encoder runs against a bitrate at all.
    pub fn is_rate_limited(args: &EncoderArgs) -> bool {
        args.option(BITRATE)
            .or_else(|| args.option(MAX_RATE))
            .is_some()
    }

    /// Writes the fields for `kbps`; the encoder applies them with its next frame.
    pub fn write(self, encoder: &mut encoder::Video, kbps: u32) {
        let scale = |value: i64| value * i64::from(kbps) / self.configured_kbps;
        #[allow(
            unsafe_code,
            reason = "plain field writes on a context this encoder owns"
        )]
        unsafe {
            let context = encoder.as_mut_ptr();
            if self.has_target {
                (*context).bit_rate = i64::from(kbps) * BITS_PER_KBIT;
            }
            if self.max_rate > 0 {
                (*context).rc_max_rate = scale(self.max_rate);
            }
            if self.buffer > 0 {
                (*context).rc_buffer_size =
                    i32::try_from(scale(i64::from(self.buffer))).unwrap_or(self.buffer);
            }
        }
    }
}
