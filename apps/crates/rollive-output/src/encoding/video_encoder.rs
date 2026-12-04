use std::sync::Arc;

use ffmpeg_next::{Dictionary, Packet, Rational, codec, encoder, format};
use rollive_media::Picture;
use rollive_setup::{EncoderId, PlaneShape, VideoEncoderSettings, X264Settings};

use super::bitrate_mode::BitrateMode;
use super::borrowed_frame::borrowed_frame;
use super::color_tags::ColorTags;
use super::encoder_args::EncoderArgs;
use super::encoder_settings::EncoderSettings;
use super::frame_pool::FramePool;
#[cfg(target_os = "macos")]
use super::hardware_frames::HardwareFrames;
use super::header_match::headers_fit;
use super::option_keys::GOP;
use super::rate_fields::RateFields;
use crate::encoded_packet::EncodedPacket;
use crate::error::OutputError;
use crate::libav::init_libav;
use crate::nal_priority::NalPriority;
use crate::stream_spec::StreamSpec;
use crate::track::Track;

/// One libav video encoder fed with ready-made pictures, read in place when their layout allows;
/// frames carry their own presentation index in `1 / fps` units.
#[allow(missing_debug_implementations, reason = "libav contexts are not Debug")]
pub struct VideoEncoder {
    encoder: encoder::Video,
    settings: EncoderSettings,
    time_base: Rational,
    fallback: bool,
    /// The encoder settings actually open, x264's after a fallback.
    running: VideoEncoderSettings,
    bitrate: BitrateMode,
    rates: RateFields,
    target_kbps: u32,
    pending_kbps: Option<u32>,
    /// Frames between keyframes, when the settings fix it.
    gop: Option<u64>,
    frames_since_open: u64,
    frames: FramePool,
    /// The device and pool it opened on when it reads pictures from their surfaces.
    #[cfg(target_os = "macos")]
    hardware: Option<HardwareFrames>,
}

impl VideoEncoder {
    /// Opens the chosen encoder, or x264 at the same bitrate when it cannot open.
    pub fn open(settings: &EncoderSettings) -> Result<Self, OutputError> {
        init_libav()?;
        let rate = settings.rate.sanitized();
        let chosen = EncoderArgs::for_settings(&settings.encoder, rate, settings.low_latency);
        #[cfg(target_os = "macos")]
        if let Some(hardware) = HardwareFrames::for_encoder(settings)
            && let Ok(encoder) = open_on_surfaces(&chosen, settings, &hardware)
        {
            let mut opened = Self::new(encoder, settings, &chosen, settings.encoder.clone());
            opened.hardware = Some(hardware);
            return Ok(opened);
        }
        if let Ok(encoder) = open_with(&chosen, settings) {
            return Ok(Self::new(
                encoder,
                settings,
                &chosen,
                settings.encoder.clone(),
            ));
        }
        if settings.encoder.id() == EncoderId::X264 {
            return Err(OutputError::NoEncoder);
        }
        let mut x264 = X264Settings::default();
        if let Some(kbps) = settings.encoder.bitrate_kbps() {
            x264.bitrate_kbps = kbps;
        }
        let running = VideoEncoderSettings::X264(x264);
        let fallback = EncoderArgs::for_settings(&running, rate, settings.low_latency);
        let encoder = open_with(&fallback, settings).map_err(|_| OutputError::NoEncoder)?;
        Ok(Self::new(encoder, settings, &fallback, running))
    }

    fn new(
        encoder: encoder::Video,
        settings: &EncoderSettings,
        args: &EncoderArgs,
        running: VideoEncoderSettings,
    ) -> Self {
        let rate = settings.rate.sanitized();
        let target_kbps = running.bitrate_kbps().unwrap_or_default();
        let pixel = ColorTags::of(&settings.color).pixel;
        Self {
            rates: RateFields::read(&encoder, args, target_kbps),
            bitrate: BitrateMode::of(running.id(), RateFields::is_rate_limited(args)),
            encoder,
            settings: settings.clone(),
            time_base: time_base(rate),
            fallback: running != settings.encoder,
            target_kbps,
            pending_kbps: None,
            gop: args.option(GOP).and_then(|gop| gop.parse().ok()),
            frames_since_open: 0,
            frames: FramePool::new(pixel, (settings.width, settings.height)),
            #[cfg(target_os = "macos")]
            hardware: None,
            running,
        }
    }

    /// True when the chosen encoder failed and x264 runs instead.
    pub fn fallback(&self) -> bool {
        self.fallback
    }

    /// Whether it reads pictures from the GPU-shareable surfaces they were drawn into.
    #[cfg(target_os = "macos")]
    pub fn reads_surfaces(&self) -> bool {
        self.hardware.is_some()
    }

    #[cfg(not(target_os = "macos"))]
    #[allow(clippy::unused_self, reason = "only macOS hands encoders surfaces yet")]
    pub fn reads_surfaces(&self) -> bool {
        false
    }

    /// Moves the running encoder to `kbps`: encoders libavcodec reconfigures change with the
    /// next frame, the rest are opened again at the next keyframe they would have produced.
    pub fn set_bitrate(&mut self, kbps: u32) {
        if kbps == self.target_kbps {
            return;
        }
        self.target_kbps = kbps;
        match self.bitrate {
            BitrateMode::Live => self.rates.write(&mut self.encoder, kbps),
            BitrateMode::Reopen => self.pending_kbps = Some(kbps),
            BitrateMode::Fixed => {}
        }
    }

    pub fn spec(&self) -> StreamSpec {
        StreamSpec {
            track: Track::Video,
            parameters: (&self.encoder).into(),
            time_base: self.time_base,
            title: None,
        }
    }

    /// Encodes `picture` shown at frame index `pts`; pictures of another size are skipped.
    pub fn encode(
        &mut self,
        picture: &Arc<dyn Picture>,
        pts: i64,
    ) -> Result<Vec<EncodedPacket>, OutputError> {
        let (width, height) = (self.settings.width, self.settings.height);
        if picture.size() != (width, height) {
            return Ok(Vec::new());
        }
        let pixel = ColorTags::of(&self.settings.color).pixel;
        let shapes = self.settings.color.format.planes(width, height);
        let mut packets = self.reopen_if_due();
        if self.send(picture, pts, pixel, &shapes)? {
            self.frames_since_open += 1;
            packets.extend(drain(&mut self.encoder, self.time_base));
        }
        Ok(packets)
    }

    /// Sends `picture` the way the encoder reads it: its surface as it is, its planes in place
    /// or copied. False when it offers neither, so it is skipped.
    fn send(
        &mut self,
        picture: &Arc<dyn Picture>,
        pts: i64,
        pixel: format::Pixel,
        shapes: &[PlaneShape],
    ) -> Result<bool, OutputError> {
        let readable = shapes
            .first()
            .is_some_and(|shape| picture.plane(0, shape.row_bytes()).is_some());
        #[cfg(target_os = "macos")]
        if let Some(hardware) = &self.hardware {
            let frame = hardware.wrap(picture).or_else(|| {
                let copy = readable.then(|| self.frames.copy_of(picture.as_ref(), shapes));
                copy.and_then(|copy| hardware.upload(copy))
            });
            let Some(mut frame) = frame else {
                return Ok(false);
            };
            frame.set_pts(Some(pts));
            self.encoder.send_frame(&frame)?;
            return Ok(true);
        }
        if let Some(mut borrowed) = borrowed_frame(picture, pixel, shapes) {
            borrowed.set_pts(Some(pts));
            self.encoder.send_frame(&borrowed)?;
        } else if readable {
            let copy = self.frames.copy_of(picture.as_ref(), shapes);
            copy.set_pts(Some(pts));
            self.encoder.send_frame(copy)?;
        } else {
            return Ok(false);
        }
        Ok(true)
    }

    fn open_again(&self, args: &EncoderArgs) -> Result<encoder::Video, OutputError> {
        #[cfg(target_os = "macos")]
        if let Some(hardware) = &self.hardware {
            return open_on_surfaces(args, &self.settings, hardware);
        }
        open_with(args, &self.settings)
    }

    pub fn flush(&mut self) -> Result<Vec<EncodedPacket>, OutputError> {
        self.encoder.send_eof()?;
        Ok(drain(&mut self.encoder, self.time_base))
    }

    /// Swaps in an encoder at the pending bitrate when a keyframe is due, returning what the
    /// old one still held. Receivers took the stream's headers when it began, so an encoder
    /// whose headers would not fit them is dropped and the bitrate stays as it is from then on.
    fn reopen_if_due(&mut self) -> Vec<EncodedPacket> {
        let key_due = self
            .gop
            .is_none_or(|gop| self.frames_since_open.is_multiple_of(gop.max(1)));
        let Some(kbps) = self.pending_kbps.filter(|_| key_due) else {
            return Vec::new();
        };
        self.pending_kbps = None;
        let mut running = self.running.clone();
        running.set_bitrate_kbps(kbps);
        let rate = self.settings.rate.sanitized();
        let args = EncoderArgs::for_settings(&running, rate, self.settings.low_latency);
        let fresh = self
            .open_again(&args)
            .ok()
            .filter(|fresh| headers_fit(fresh.id(), extradata(&self.encoder), extradata(fresh)));
        let Some(fresh) = fresh else {
            self.bitrate = BitrateMode::Fixed;
            return Vec::new();
        };
        let mut old = std::mem::replace(&mut self.encoder, fresh);
        self.frames_since_open = 0;
        if old.send_eof().is_err() {
            return Vec::new();
        }
        drain(&mut old, self.time_base)
    }
}

fn drain(encoder: &mut encoder::Video, time_base: Rational) -> Vec<EncodedPacket> {
    let mut packets = Vec::new();
    let mut packet = Packet::empty();
    let codec = encoder.id();
    while encoder.receive_packet(&mut packet).is_ok() {
        let data = packet.data().unwrap_or_default();
        let priority = NalPriority::of(codec, data, packet.is_key());
        packets.push(EncodedPacket {
            priority,
            packet: std::mem::replace(&mut packet, Packet::empty()),
            time_base,
        });
    }
    packets
}

/// The stream headers (parameter sets) the encoder produced when it opened.
fn extradata(encoder: &encoder::Video) -> &[u8] {
    #[allow(
        unsafe_code,
        reason = "libav owns the buffer for as long as the context lives"
    )]
    unsafe {
        let context = encoder.as_ptr();
        let size = usize::try_from((*context).extradata_size).unwrap_or(0);
        if (*context).extradata.is_null() || size == 0 {
            return &[];
        }
        std::slice::from_raw_parts((*context).extradata, size)
    }
}

fn time_base(rate: rollive_setup::FrameRate) -> Rational {
    Rational(
        i32::try_from(rate.den).unwrap_or(1),
        i32::try_from(rate.num).unwrap_or(i32::MAX),
    )
}

fn open_with(
    args: &EncoderArgs,
    settings: &EncoderSettings,
) -> Result<encoder::Video, OutputError> {
    let (codec, video, options) = configured(args, settings)?;
    Ok(video.open_as_with(codec, options)?)
}

#[cfg(target_os = "macos")]
fn open_on_surfaces(
    args: &EncoderArgs,
    settings: &EncoderSettings,
    hardware: &HardwareFrames,
) -> Result<encoder::Video, OutputError> {
    let (codec, mut video, options) = configured(args, settings)?;
    if !hardware.attach(&mut video) {
        return Err(OutputError::NoEncoder);
    }
    Ok(video.open_as_with(codec, options)?)
}

/// An encoder context for `args` and `settings`, not yet open, with the options to open it with.
fn configured(
    args: &EncoderArgs,
    settings: &EncoderSettings,
) -> Result<
    (
        ffmpeg_next::Codec,
        encoder::video::Video,
        Dictionary<'static>,
    ),
    OutputError,
> {
    let codec = encoder::find_by_name(args.codec).ok_or(OutputError::NoEncoder)?;
    let mut video = codec::context::Context::new_with_codec(codec)
        .encoder()
        .video()?;
    let rate = settings.rate.sanitized();
    let tags = ColorTags::of(&settings.color);
    video.set_width(settings.width);
    video.set_height(settings.height);
    video.set_format(tags.pixel);
    video.set_time_base(time_base(rate));
    video.set_frame_rate(Some(Rational(
        i32::try_from(rate.num).unwrap_or(i32::MAX),
        i32::try_from(rate.den).unwrap_or(1),
    )));
    video.set_colorspace(tags.space);
    video.set_color_range(tags.range);
    video.set_flags(codec::Flags::GLOBAL_HEADER);
    let mut options = Dictionary::new();
    for (key, value) in &args.options {
        options.set(key, value);
    }
    // ffmpeg-next exposes no setter for primaries and transfer on the encoder context.
    #[allow(
        unsafe_code,
        reason = "plain field writes on a context this function owns"
    )]
    unsafe {
        let context = video.as_mut_ptr();
        (*context).color_primaries = tags.primaries.into();
        (*context).color_trc = tags.transfer.into();
    }
    Ok((codec, video, options))
}
