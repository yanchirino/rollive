use rollive_media::units::{AUDIO_RATE, STEREO};
use rollive_output::{
    AudioCodec, AudioEncoderSettings, EncoderSettings, OutputRequest, PictureKey,
};
use rollive_render::MixSettings;
use rollive_setup::{
    ColorSettings, Destination, FrameRate, OutputCanvas, Platform, RecordingQuality, Setup,
    StreamProtocol, VideoEncoderSettings,
};

#[allow(clippy::cast_possible_truncation, reason = "stereo is two channels")]
pub const CHANNELS: u16 = STEREO as u16;
const PROGRAM_TRACK: usize = 0;

/// How the render makes the pictures of `key`: resampled with the setup's downscale filter.
pub fn mix_settings(setup: &Setup, key: PictureKey) -> MixSettings {
    MixSettings {
        output: key.size,
        filter: setup.video.scale_filter,
        color: key.color,
    }
}

pub fn video_settings(setup: &Setup, encoder: &VideoEncoderSettings) -> EncoderSettings {
    video_settings_for(
        setup.video.output(),
        setup.video.frame_rate(),
        setup.video.color,
        encoder,
    )
}

pub fn video_settings_for(
    (width, height): (u32, u32),
    rate: FrameRate,
    color: ColorSettings,
    encoder: &VideoEncoderSettings,
) -> EncoderSettings {
    EncoderSettings {
        canvas: OutputCanvas::Main,
        width,
        height,
        rate,
        color,
        encoder: encoder.clone(),
        low_latency: false,
        dynamic: false,
    }
}

pub fn audio_settings(track: usize, kbps: u32) -> AudioEncoderSettings {
    AudioEncoderSettings {
        track,
        kbps,
        sample_rate: AUDIO_RATE,
        channels: CHANNELS,
        codec: AudioCodec::Aac,
    }
}

/// The VOD track goes out when enabled and some streamed destination is Twitch.
pub fn has_vod(setup: &Setup, streamed: &[Destination]) -> bool {
    setup.stream.vod.enabled && streamed.iter().any(|d| d.platform == Platform::Twitch)
}

fn streams_over(streamed: &[Destination], protocol: StreamProtocol) -> bool {
    streamed.iter().any(|d| d.protocol() == protocol)
}

/// Program audio on track 1, plus the VOD track when it applies. With a WHIP destination the
/// program audio is also encoded to Opus and the shared video drops B-frames, which WebRTC
/// cannot carry; WHIP and SRT both ask the encoder for low latency. With dynamic bitrate the
/// video encoder is the stream's own.
pub fn stream_request(setup: &Setup, streamed: &[Destination]) -> OutputRequest {
    let stream = &setup.stream;
    let mut audio = vec![audio_settings(PROGRAM_TRACK, stream.audio_kbps)];
    if has_vod(setup, streamed) {
        audio.push(audio_settings(stream.vod.index(), stream.audio_kbps));
    }
    let whip = streams_over(streamed, StreamProtocol::Whip);
    let low_latency = whip || streams_over(streamed, StreamProtocol::Srt);
    let encoder = if whip {
        audio.push(AudioEncoderSettings {
            codec: AudioCodec::Opus,
            ..audio_settings(PROGRAM_TRACK, stream.audio_kbps)
        });
        stream.encoder.without_bframes()
    } else {
        stream.encoder.clone()
    };
    OutputRequest {
        video: Some(EncoderSettings {
            low_latency,
            dynamic: stream.dynamic_bitrate,
            ..video_settings(setup, &encoder)
        }),
        audio,
    }
}

/// `request` with its video taken from the vertical canvas; the audio stays the same mix.
#[must_use]
pub fn vertical_request(setup: &Setup, mut request: OutputRequest) -> OutputRequest {
    if let Some(video) = &mut request.video {
        video.canvas = OutputCanvas::Vertical;
        (video.width, video.height) = setup.output_size(OutputCanvas::Vertical);
    }
    request
}

/// The streaming encoder unless the recording has its own quality.
pub fn recording_encoder(setup: &Setup) -> &VideoEncoderSettings {
    match setup.recording.quality {
        RecordingQuality::SameAsStream => &setup.stream.encoder,
        RecordingQuality::Own => &setup.recording.encoder,
    }
}

/// The recording's encoder and one AAC encoder per recorded track; the replay reads the same.
pub fn recording_request(setup: &Setup) -> OutputRequest {
    let recording = &setup.recording;
    OutputRequest {
        video: Some(video_settings(setup, recording_encoder(setup))),
        audio: recording
            .track_indexes()
            .into_iter()
            .map(|track| audio_settings(track, recording.audio_kbps))
            .collect(),
    }
}
