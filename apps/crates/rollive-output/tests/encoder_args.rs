use rollive_output::EncoderArgs;
use rollive_setup::{
    CodecProfile, EncoderId, FrameRate, HardwareCodec, HardwareRateControl, NvencPreset,
    NvencSettings, PresetHardwareSettings, ProResSettings, ProResVariant, SpatialAq, SpeedPreset,
    VideoEncoderSettings, VideoToolboxSettings, VtRateControl, X264Preset, X264Profile,
    X264RateControl, X264Settings, X264Tune,
};

const RATE: FrameRate = FrameRate::new(30, 1);

#[allow(
    clippy::needless_pass_by_value,
    reason = "callers build the settings inline"
)]
fn args(settings: VideoEncoderSettings) -> EncoderArgs {
    EncoderArgs::for_settings(&settings, RATE, false)
}

#[test]
fn x264_defaults_are_veryfast_cbr_with_two_second_keyframes() {
    let defaults = args(EncoderId::X264.defaults());
    assert_eq!(defaults.codec, "libx264");
    assert_eq!(defaults.option("preset"), Some("veryfast"));
    assert_eq!(defaults.option("b"), Some("6000k"));
    assert_eq!(defaults.option("maxrate"), Some("6000k"));
    assert_eq!(defaults.option("bufsize"), Some("6000k"));
    assert_eq!(defaults.option("g"), Some("60"));
    assert_eq!(defaults.option("x264-params"), Some("filler=1"));
    assert_eq!(defaults.option("profile"), None);
    assert_eq!(defaults.option("tune"), None);
}

#[test]
fn x264_rate_controls_map_to_libav_options() {
    let base = X264Settings {
        bitrate_kbps: 2500,
        use_buffer: true,
        buffer_kbps: 5000,
        crf: 18,
        keyint_s: 0,
        preset: X264Preset::Slow,
        profile: X264Profile::High,
        tune: X264Tune::ZeroLatency,
        options: "bframes=0  ref=2".into(),
        rate_control: X264RateControl::Abr,
    };
    let abr = args(VideoEncoderSettings::X264(base.clone()));
    assert_eq!(abr.option("bufsize"), Some("5000k"));
    assert_eq!(abr.option("x264-params"), Some("bframes=0:ref=2"));
    assert_eq!(abr.option("g"), None);
    assert_eq!(abr.option("profile"), Some("high"));
    assert_eq!(abr.option("tune"), Some("zerolatency"));
    let vbr = args(VideoEncoderSettings::X264(X264Settings {
        rate_control: X264RateControl::Vbr,
        ..base.clone()
    }));
    assert_eq!(vbr.option("crf"), Some("18"));
    assert_eq!(vbr.option("maxrate"), Some("2500k"));
    assert_eq!(vbr.option("b"), None);
    let crf = args(VideoEncoderSettings::X264(X264Settings {
        rate_control: X264RateControl::Crf,
        options: String::new(),
        ..base
    }));
    assert_eq!(crf.option("crf"), Some("18"));
    assert_eq!(crf.option("maxrate"), None);
    assert_eq!(crf.option("x264-params"), None);
}

#[test]
fn videotoolbox_maps_rate_control_quality_and_limits() {
    let cbr = VideoToolboxSettings {
        rate_control: VtRateControl::Cbr,
        ..VideoToolboxSettings::for_codec(HardwareCodec::H264)
    };
    let a = args(VideoEncoderSettings::VideoToolbox(cbr.clone()));
    assert_eq!(a.codec, "h264_videotoolbox");
    assert_eq!(a.option("constant_bit_rate"), Some("1"));
    assert_eq!(a.option("profile"), Some("high"));
    assert_eq!(a.option("bf"), Some("2"));
    assert_eq!(a.option("g"), Some("60"));
    assert_eq!(a.option("spatial_aq"), None);
    let crf = VideoToolboxSettings {
        rate_control: VtRateControl::Crf,
        quality: 60,
        limit_bitrate: true,
        max_bitrate_kbps: 8000,
        max_bitrate_window_ms: 1500,
        bframes: false,
        spatial_aq: SpatialAq::Disabled,
        profile: CodecProfile::Main10,
        ..VideoToolboxSettings::for_codec(HardwareCodec::Hevc)
    };
    let b = args(VideoEncoderSettings::VideoToolbox(crf));
    assert_eq!(b.codec, "hevc_videotoolbox");
    assert_eq!(b.option("flags"), Some("+qscale"));
    assert_eq!(b.option("global_quality"), Some("7080"));
    assert_eq!(b.option("maxrate"), Some("8000k"));
    assert_eq!(b.option("bufsize"), Some("12000k"));
    assert_eq!(b.option("bf"), Some("0"));
    assert_eq!(b.option("spatial_aq"), Some("0"));
    assert_eq!(b.option("profile"), Some("main10"));
    let abr = VideoToolboxSettings {
        rate_control: VtRateControl::Abr,
        spatial_aq: SpatialAq::Enabled,
        ..cbr
    };
    let c = args(VideoEncoderSettings::VideoToolbox(abr));
    assert_eq!(c.option("constant_bit_rate"), None);
    assert_eq!(c.option("spatial_aq"), Some("1"));
}

#[test]
fn prores_variants_pick_the_profile() {
    let variants = [
        (ProResVariant::Proxy, "proxy"),
        (ProResVariant::Lt, "lt"),
        (ProResVariant::Standard, "standard"),
        (ProResVariant::Hq, "hq"),
        (ProResVariant::P4444, "4444"),
        (ProResVariant::P4444Xq, "xq"),
    ];
    for (variant, profile) in variants {
        let a = args(VideoEncoderSettings::ProRes(ProResSettings { variant }));
        assert_eq!(a.codec, "prores_videotoolbox");
        assert_eq!(a.option("profile"), Some(profile));
    }
}

#[test]
fn gpu_families_build_their_own_options() {
    let mut nvenc = NvencSettings::for_codec(HardwareCodec::Hevc);
    nvenc.preset = NvencPreset::P7;
    nvenc.common.rate_control = HardwareRateControl::Cqp;
    nvenc.common.cqp = 22;
    let nv = args(VideoEncoderSettings::Nvenc(nvenc));
    assert_eq!(nv.codec, "hevc_nvenc");
    assert_eq!(
        (nv.option("preset"), nv.option("rc"), nv.option("qp")),
        (Some("p7"), Some("constqp"), Some("22"))
    );
    assert_eq!(nv.option("profile"), Some("main"));
    let mut qsv = PresetHardwareSettings::for_codec(HardwareCodec::H264);
    qsv.preset = SpeedPreset::Quality;
    qsv.common.rate_control = HardwareRateControl::Vbr;
    qsv.common.max_bitrate_kbps = 9000;
    let qs = args(VideoEncoderSettings::Qsv(qsv));
    assert_eq!(qs.codec, "h264_qsv");
    assert_eq!(
        (qs.option("preset"), qs.option("maxrate")),
        (Some("veryslow"), Some("9000k"))
    );
    let mut cqp = qsv;
    cqp.common.rate_control = HardwareRateControl::Cqp;
    assert_eq!(
        args(VideoEncoderSettings::Qsv(cqp)).option("global_quality"),
        Some("2360")
    );
    let mut amf = PresetHardwareSettings::for_codec(HardwareCodec::H264);
    amf.preset = SpeedPreset::Speed;
    let am = args(VideoEncoderSettings::Amf(amf));
    assert_eq!(
        (am.codec, am.option("quality"), am.option("rc")),
        ("h264_amf", Some("speed"), Some("cbr"))
    );
    amf.common.rate_control = HardwareRateControl::Vbr;
    assert_eq!(
        args(VideoEncoderSettings::Amf(amf)).option("rc"),
        Some("vbr_peak")
    );
    amf.common.rate_control = HardwareRateControl::Cqp;
    assert_eq!(
        args(VideoEncoderSettings::Amf(amf)).option("qp_p"),
        Some("20")
    );
    let vaapi = EncoderId::VaapiHevc.defaults();
    let va = args(vaapi);
    assert_eq!(
        (va.codec, va.option("rc_mode")),
        ("hevc_vaapi", Some("CBR"))
    );
    let VideoEncoderSettings::Vaapi(mut cq) = EncoderId::VaapiH264.defaults() else {
        unreachable!()
    };
    cq.rate_control = HardwareRateControl::Cqp;
    let cqp_args = args(VideoEncoderSettings::Vaapi(cq));
    assert_eq!(
        (cqp_args.option("rc_mode"), cqp_args.option("qp")),
        (Some("CQP"), Some("20"))
    );
    cq.rate_control = HardwareRateControl::Vbr;
    assert_eq!(
        args(VideoEncoderSettings::Vaapi(cq)).option("rc_mode"),
        Some("VBR")
    );
    assert_eq!(
        args(EncoderId::NvencH264.defaults()).option("rc"),
        Some("cbr")
    );
}

#[test]
fn fractional_rates_give_whole_keyframe_distances() {
    let ntsc = EncoderArgs::for_settings(
        &EncoderId::X264.defaults(),
        FrameRate::new(30_000, 1001),
        false,
    );
    assert_eq!(ntsc.option("g"), Some("59"));
}

#[test]
fn videotoolbox_encodes_in_real_time_and_live_transports_drop_reordering() {
    let vt =
        VideoEncoderSettings::VideoToolbox(VideoToolboxSettings::for_codec(HardwareCodec::H264));
    let at_30 = EncoderArgs::for_settings(&vt, RATE, false);
    assert_eq!(at_30.option("realtime"), Some("1"));
    assert_eq!(at_30.option("prio_speed"), None);
    assert_eq!(at_30.option("bf"), Some("2"));
    let at_60 = EncoderArgs::for_settings(&vt, FrameRate::new(60, 1), false);
    assert_eq!(at_60.option("prio_speed"), Some("1"));
    let ntsc_60 = EncoderArgs::for_settings(&vt, FrameRate::new(60_000, 1001), false);
    assert_eq!(ntsc_60.option("prio_speed"), Some("1"));
    let ntsc_30 = EncoderArgs::for_settings(&vt, FrameRate::new(30_000, 1001), false);
    assert_eq!(ntsc_30.option("prio_speed"), None);
    let live = EncoderArgs::for_settings(&vt, RATE, true);
    assert_eq!(live.option("realtime"), Some("1"));
    assert_eq!(live.option("bf"), Some("0"));
    let x264 = EncoderArgs::for_settings(&EncoderId::X264.defaults(), RATE, true);
    assert_eq!(x264, args(EncoderId::X264.defaults()));
}
