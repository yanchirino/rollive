use std::time::Duration;

use rollive_setup::{
    COMMON_FRAME_RATES, CodecProfile, ColorFormat, ColorRange, ColorSettings, ColorSpace,
    EncoderId, FrameRate, HardwareCodec, PlaneShape, ProResVariant, RecordingContainer, SpatialAq,
    VideoEncoderSettings, VideoToolboxSettings, VodTrack, VtRateControl, X264Preset, X264Profile,
    X264RateControl,
};

#[test]
fn frame_rates_are_exact_fractions() {
    let ntsc = FrameRate::new(30_000, 1001);
    assert!((ntsc.as_f64() - 29.97).abs() < 0.001);
    assert_eq!(ntsc.frame_start(30_000), Duration::from_secs(1001));
    assert_eq!(ntsc.frames_in(Duration::from_secs(1001)), 30_000);
    assert_eq!(ntsc.ceil(), 30);
    assert_eq!(FrameRate::new(0, 0).sanitized(), FrameRate::new(1, 1));
    assert_eq!(COMMON_FRAME_RATES.len(), 10);
    assert!(COMMON_FRAME_RATES.contains(&FrameRate::new(24_000, 1001)));
    assert!(COMMON_FRAME_RATES.contains(&FrameRate::new(60_000, 1001)));
}

#[test]
fn every_encoder_brings_its_own_defaults() {
    for id in EncoderId::ALL {
        assert_eq!(id.defaults().id(), id);
        assert_eq!(id.is_hardware(), id != EncoderId::X264);
    }
    let VideoEncoderSettings::X264(x264) = EncoderId::X264.defaults() else {
        unreachable!()
    };
    assert_eq!(x264.rate_control, X264RateControl::Cbr);
    assert_eq!((x264.bitrate_kbps, x264.keyint_s), (6000, 2));
    assert_eq!(x264.preset, X264Preset::Veryfast);
    assert_eq!(x264.profile, X264Profile::None);
    let vt = VideoToolboxSettings::for_codec(HardwareCodec::H264);
    assert!(matches!(
        vt.rate_control,
        VtRateControl::Cbr | VtRateControl::Abr
    ));
    assert_eq!(
        (vt.quality, vt.keyint_s, vt.max_bitrate_window_ms),
        (60, 2, 1500)
    );
    assert!(vt.bframes);
    assert_eq!(vt.profile, CodecProfile::High);
    assert_eq!(vt.spatial_aq, SpatialAq::Auto);
    assert_eq!(
        VideoToolboxSettings::for_codec(HardwareCodec::Hevc).profile,
        CodecProfile::Main
    );
    let VideoEncoderSettings::ProRes(prores) = EncoderId::ProRes.defaults() else {
        unreachable!()
    };
    assert_eq!(prores.variant, ProResVariant::Standard);
}

#[test]
fn bitrates_are_read_and_written_across_families() {
    for id in EncoderId::ALL {
        let mut settings = id.defaults();
        settings.set_bitrate_kbps(4321);
        let expected = (id != EncoderId::ProRes).then_some(4321);
        assert_eq!(settings.bitrate_kbps(), expected);
    }
    let json = serde_json::to_value(EncoderId::NvencHevc.defaults()).unwrap();
    assert_eq!(json["family"], "nvenc");
    assert_eq!(json["codec"], "hevc");
    assert_eq!(json["preset"], "p5");
    let default = VideoEncoderSettings::default();
    let platform = if cfg!(target_os = "macos") {
        EncoderId::VideoToolboxH264
    } else {
        EncoderId::X264
    };
    assert_eq!(default.id(), platform);
}

#[test]
fn reordering_turns_off_in_every_family() {
    for id in EncoderId::ALL {
        let plain = id.defaults().without_bframes();
        let json = serde_json::to_value(&plain).unwrap();
        match plain {
            VideoEncoderSettings::X264(s) => assert_eq!(s.options, "bframes=0"),
            VideoEncoderSettings::VideoToolbox(s) => assert!(!s.bframes),
            VideoEncoderSettings::ProRes(_) => assert_eq!(plain_json(id), json),
            _ => assert_eq!(json["bframes"], 0, "{id:?}"),
        }
    }
    let mut x264 = EncoderId::X264.defaults();
    if let VideoEncoderSettings::X264(s) = &mut x264 {
        s.options = "aq-mode=2".into();
    }
    let VideoEncoderSettings::X264(s) = x264.without_bframes() else {
        unreachable!()
    };
    assert_eq!(s.options, "aq-mode=2 bframes=0");
}

fn plain_json(id: EncoderId) -> serde_json::Value {
    serde_json::to_value(id.defaults()).unwrap()
}

#[test]
fn colour_formats_describe_their_planes() {
    let plane = |width, height, channels, bytes_per_channel| PlaneShape {
        width,
        height,
        channels,
        bytes_per_channel,
    };
    assert_eq!(
        ColorFormat::Nv12.planes(5, 3),
        [plane(5, 3, 1, 1), plane(3, 2, 2, 1)]
    );
    assert_eq!(
        ColorFormat::I010.planes(4, 2),
        [plane(4, 2, 1, 2), plane(2, 1, 1, 2), plane(2, 1, 1, 2)]
    );
    assert_eq!(
        ColorFormat::P216.planes(4, 2),
        [plane(4, 2, 1, 2), plane(2, 2, 2, 2)]
    );
    assert_eq!(ColorFormat::Rgb.planes(2, 2), [plane(2, 2, 4, 1)]);
    assert_eq!(ColorFormat::I444.planes(2, 2)[2], plane(2, 2, 1, 1));
    assert_eq!(plane(4, 2, 2, 2).len(), 32);
    assert!(plane(0, 2, 1, 1).is_empty());
    assert!(ColorFormat::P010.is_high_precision() && !ColorFormat::Nv12.is_high_precision());
    let hdr = ColorSettings {
        space: ColorSpace::Bt2100Pq,
        ..ColorSettings::default()
    };
    assert!(hdr.wide_canvas());
    let p010 = ColorSettings {
        format: ColorFormat::P010,
        ..ColorSettings::default()
    };
    assert!(p010.wide_canvas());
    assert!(ColorSettings::default().fits_surface() && p010.fits_surface());
    let full = ColorSettings {
        range: ColorRange::Full,
        ..ColorSettings::default()
    };
    let planar = ColorSettings {
        format: ColorFormat::I420,
        ..ColorSettings::default()
    };
    assert!(!full.fits_surface() && !planar.fits_surface());
    assert_eq!(ColorSpace::Bt601.luma_weights(), (0.299, 0.114));
    assert!(ColorSpace::Bt2100Hlg.is_hdr() && !ColorSpace::Srgb.is_hdr());
}

#[test]
fn containers_and_vod_tracks() {
    let expected = if cfg!(target_os = "macos") {
        RecordingContainer::HybridMov
    } else {
        RecordingContainer::HybridMp4
    };
    assert_eq!(RecordingContainer::default(), expected);
    let extensions: Vec<_> = RecordingContainer::ALL
        .iter()
        .map(|c| c.extension())
        .collect();
    assert_eq!(
        extensions,
        ["flv", "mkv", "mp4", "mov", "mp4", "mov", "mp4", "mov", "ts"]
    );
    assert_eq!(VodTrack::default().index(), 1);
    assert_eq!(
        VodTrack {
            enabled: true,
            track: 0
        }
        .index(),
        0
    );
}

#[test]
fn the_first_hardware_encoder_is_preferred() {
    use rollive_setup::preferred_encoder;
    assert_eq!(preferred_encoder(&[]), EncoderId::X264);
    assert_eq!(
        preferred_encoder(&[EncoderId::X264, EncoderId::ProRes]),
        EncoderId::X264
    );
    assert_eq!(
        preferred_encoder(&[
            EncoderId::X264,
            EncoderId::AmfH264,
            EncoderId::NvencHevc,
            EncoderId::NvencH264,
        ]),
        EncoderId::NvencH264
    );
    assert_eq!(
        preferred_encoder(&[EncoderId::VaapiH264, EncoderId::QsvH264]),
        EncoderId::QsvH264
    );
    assert_eq!(
        preferred_encoder(&EncoderId::ALL),
        EncoderId::VideoToolboxH264
    );
}

#[test]
fn switching_encoder_keeps_the_bitrate() {
    let mut x264 = EncoderId::X264.defaults();
    x264.set_bitrate_kbps(3500);
    let nvenc = x264.switched_to(EncoderId::NvencH264);
    assert_eq!(nvenc.id(), EncoderId::NvencH264);
    assert_eq!(nvenc.bitrate_kbps(), Some(3500));
    let prores = EncoderId::ProRes.defaults();
    assert_eq!(
        prores.switched_to(EncoderId::QsvH264),
        EncoderId::QsvH264.defaults()
    );
}
