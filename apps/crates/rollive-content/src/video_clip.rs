use std::path::Path;

use ffmpeg_next::format::context::Input;
use ffmpeg_next::{Rational, decoder, frame, media};
use rollive_media::Frame;
use rollive_media::units::{MICROS_PER_MS, MICROS_PER_SECOND};
use rollive_scene::NORMAL_SPEED_PERCENT;

use crate::error::ContentError;
use crate::playback_ms::playback_ms;
use crate::video_context::video_context;
use crate::video_converter::VideoConverter;

/// Plays a video file forward as RGBA frames looked up by elapsed time.
#[allow(missing_debug_implementations, reason = "libav contexts are not Debug")]
pub struct VideoClip {
    input: Input,
    stream: usize,
    time_base: Rational,
    frames: Option<u64>,
    decoder: decoder::Video,
    converter: VideoConverter,
    current: Option<Frame>,
    pending: Option<(i64, Frame)>,
    ended: bool,
    shown: u64,
}

impl VideoClip {
    pub fn open(path: &Path) -> Result<Self, ContentError> {
        ffmpeg_next::init()?;
        let input = ffmpeg_next::format::input(path)?;
        let stream = input
            .streams()
            .best(media::Type::Video)
            .ok_or(ContentError::NoVideo)?;
        let context = video_context(&stream.parameters())?;
        let declared = u64::try_from(stream.frames()).ok().filter(|n| *n > 0);
        let rate = stream.avg_frame_rate();
        let duration_us = u64::try_from(input.duration()).unwrap_or(0);
        let counted =
            (rate.denominator() > 0 && rate.numerator() > 0 && duration_us > 0).then(|| {
                duration_us * u64::try_from(rate.numerator()).unwrap_or(0)
                    / u64::try_from(rate.denominator()).unwrap_or(1)
                    / MICROS_PER_SECOND.cast_unsigned()
            });
        Ok(Self {
            frames: declared.or(counted).filter(|n| *n > 0),
            stream: stream.index(),
            time_base: stream.time_base(),
            decoder: context.decoder().video()?,
            input,
            converter: VideoConverter::default(),
            current: None,
            pending: None,
            ended: false,
            shown: 0,
        })
    }

    /// Container length, when the file declares one.
    pub fn duration_ms(&self) -> Option<u64> {
        u64::try_from(self.input.duration() / MICROS_PER_MS)
            .ok()
            .filter(|ms| *ms > 0)
    }

    /// How many pictures the clip holds, declared by the file or derived from its length.
    pub fn frame_count(&self) -> Option<u64> {
        self.frames
    }

    /// Counts frame changes, so callers upload a frame only when it is new.
    pub fn shown(&self) -> u64 {
        self.shown
    }

    /// The frame on screen `ms` after the start; decoding only moves forward.
    pub fn frame_at(&mut self, ms: u64) -> Option<&Frame> {
        let ms = i64::try_from(ms).unwrap_or(i64::MAX);
        loop {
            match self.pending.take() {
                Some((at, frame)) if at <= ms => {
                    self.current = Some(frame);
                    self.shown += 1;
                }
                Some(ahead) => {
                    self.pending = Some(ahead);
                    break;
                }
                None if self.ended => break,
                None => {
                    self.pending = self.next_frame();
                    self.ended = self.pending.is_none();
                }
            }
        }
        self.current.as_ref()
    }

    fn next_frame(&mut self) -> Option<(i64, Frame)> {
        let mut decoded = frame::Video::empty();
        loop {
            if self.decoder.receive_frame(&mut decoded).is_ok() {
                return self.timed(&decoded);
            }
            match self.input.packets().next() {
                Some((stream, packet)) if stream.index() == self.stream => {
                    self.decoder.send_packet(&packet).ok()?;
                }
                Some(_) => {}
                None => {
                    self.decoder.send_eof().ok()?;
                    self.decoder.receive_frame(&mut decoded).ok()?;
                    return self.timed(&decoded);
                }
            }
        }
    }

    fn timed(&mut self, decoded: &frame::Video) -> Option<(i64, Frame)> {
        let speed = i64::from(NORMAL_SPEED_PERCENT);
        let at = playback_ms(decoded.timestamp(), self.time_base, 0, speed);
        self.converter.convert(decoded).map(|frame| (at, frame))
    }
}
