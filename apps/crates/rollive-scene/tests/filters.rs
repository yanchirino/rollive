use rollive_scene::{
    BackgroundRemovalMode, FilterId, FilterKind, FilterPreset, FilterType, KeyAdjust, KeyColor,
    MaskMode, ScaleResolution, ScaleSampling, SceneCollection, SceneCommand, SceneError, SdrGamma,
    SourceKind, ToneTransform,
};

#[test]
fn filters_are_added_edited_reordered_and_removed() {
    let mut c = SceneCollection::new("A");
    let scene = c.program;
    let cam = c
        .add_source(
            scene,
            "cam",
            SourceKind::Camera {
                device_id: String::new(),
                format: rollive_scene::CameraFormat::default(),
                buffering: true,
            },
        )
        .unwrap();
    for filter in [FilterType::ChromaKey, FilterType::ColorCorrection] {
        c.apply(SceneCommand::AddFilter {
            source: cam,
            filter,
        })
        .unwrap();
    }
    let filters = &c.source(cam).unwrap().filters;
    assert!(matches!(filters[0].kind, FilterKind::ChromaKey { .. }));
    let mut edited = filters[1].clone();
    edited.enabled = false;
    c.apply(SceneCommand::UpdateFilter {
        source: cam,
        filter: edited.clone(),
    })
    .unwrap();
    c.apply(SceneCommand::MoveFilter {
        source: cam,
        from: 1,
        to: 0,
    })
    .unwrap();
    assert_eq!(c.source(cam).unwrap().filters[0], edited);
    c.apply(SceneCommand::RemoveFilter {
        source: cam,
        filter: edited.id,
    })
    .unwrap();
    assert_eq!(c.source(cam).unwrap().filters.len(), 1);
    let missing = SceneCommand::RemoveFilter {
        source: cam,
        filter: FilterId::new(),
    };
    assert_eq!(c.apply(missing), Err(SceneError::FilterNotFound));
    let mut ghost = edited;
    ghost.id = FilterId::default();
    let update = SceneCommand::UpdateFilter {
        source: cam,
        filter: ghost,
    };
    assert_eq!(c.apply(update), Err(SceneError::FilterNotFound));
}

#[test]
fn every_filter_type_has_neutral_settings_that_round_trip() {
    for kind in FilterType::ALL {
        let neutral = FilterKind::neutral(kind);
        let json = serde_json::to_value(&neutral).unwrap();
        assert!(json["type"].is_string());
        assert_eq!(serde_json::from_value::<FilterKind>(json).unwrap(), neutral);
        let video = !matches!(
            kind,
            FilterType::Gain
                | FilterType::Polarity
                | FilterType::NoiseSuppression
                | FilterType::HighPass
                | FilterType::NoiseGate
                | FilterType::Compressor
                | FilterType::Expander
                | FilterType::UpwardCompressor
                | FilterType::Limiter
                | FilterType::Equalizer
                | FilterType::Exciter
                | FilterType::BassBoost
                | FilterType::Monitor
        );
        assert_eq!(neutral.is_audio(), !video, "{kind:?}");
    }
}

#[test]
fn only_clock_driven_filters_are_time_based() {
    for kind in FilterType::ALL {
        let clocked = matches!(
            kind,
            FilterType::Scroll | FilterType::RenderDelay | FilterType::AsyncDelay
        );
        assert_eq!(
            FilterKind::neutral(kind).is_time_based(),
            clocked,
            "{kind:?}"
        );
    }
}

#[test]
fn video_filters_start_from_the_reference_defaults() {
    assert_eq!(
        FilterKind::neutral(FilterType::ColorCorrection),
        FilterKind::ColorCorrection {
            gamma: 0.0,
            contrast: 0.0,
            brightness: 0.0,
            saturation: 0.0,
            hue_shift: 0.0,
            opacity: 1.0,
            multiply: 0xffff_ffff,
            add: 0x0000_00ff,
        }
    );
    assert_eq!(
        FilterKind::neutral(FilterType::LumaKey),
        FilterKind::LumaKey {
            max: 1.0,
            max_smooth: 0.0,
            min: 0.0,
            min_smooth: 0.0,
        }
    );
    assert_eq!(
        FilterKind::neutral(FilterType::Sharpen),
        FilterKind::Sharpen { amount: 0.08 }
    );
    assert_eq!(
        FilterKind::neutral(FilterType::RenderDelay),
        FilterKind::RenderDelay { ms: 0 }
    );
    assert!(matches!(
        FilterKind::neutral(FilterType::Scroll),
        FilterKind::Scroll {
            horizontal: 0.0,
            vertical: 0.0,
            looping: true,
            limit_width: false,
            width: 100,
            ..
        }
    ));
    assert!(matches!(
        FilterKind::neutral(FilterType::ChromaKey),
        FilterKind::ChromaKey {
            color: KeyColor::Green,
            similarity: 400.0,
            smoothness: 80.0,
            spill: 100.0,
            adjust: KeyAdjust {
                opacity: 1.0,
                contrast: 0.0,
                ..
            },
        }
    ));
    assert!(matches!(
        FilterKind::neutral(FilterType::CropPad),
        FilterKind::CropPad { relative: true, .. }
    ));
    assert!(matches!(
        FilterKind::neutral(FilterType::Scale),
        FilterKind::Scale {
            sampling: ScaleSampling::Bicubic,
            resolution: ScaleResolution::None,
            undistort: false,
        }
    ));
    assert!(matches!(
        FilterKind::neutral(FilterType::ImageMask),
        FilterKind::ImageMask {
            mode: MaskMode::AlphaFromColor,
            stretch: false,
            ..
        }
    ));
    assert!(matches!(
        FilterKind::neutral(FilterType::HdrTonemap),
        FilterKind::HdrTonemap {
            transform: ToneTransform::SdrReinhard,
            sdr_white_level_nits: 300,
            hdr_input_maximum_nits: 4000,
            ..
        }
    ));
    assert!(matches!(
        FilterKind::neutral(FilterType::SdrOnHdr),
        FilterKind::SdrOnHdr {
            gamma: SdrGamma::Srgb,
            ..
        }
    ));
    assert!(matches!(
        FilterKind::neutral(FilterType::BackgroundRemoval),
        FilterKind::BackgroundRemoval {
            mode: BackgroundRemovalMode::Quality,
            threshold: 1.0,
            processing_interval: 1,
        }
    ));
}

#[test]
fn new_settings_serialize_in_camel_case() {
    let key = FilterKind::ColorKey {
        color: KeyColor::Custom(0x1122_33ff),
        similarity: 80.0,
        smoothness: 50.0,
        adjust: KeyAdjust::default(),
    };
    let json = serde_json::to_value(&key).unwrap();
    assert_eq!(json["color"]["custom"], 0x1122_33ff_u32);
    assert_eq!(json["adjust"]["opacity"], 1.0);
    let scale = FilterKind::Scale {
        sampling: ScaleSampling::Lanczos,
        resolution: ScaleResolution::Aspect {
            width: 4,
            height: 3,
        },
        undistort: true,
    };
    let json = serde_json::to_value(&scale).unwrap();
    assert_eq!(json["resolution"]["type"], "aspect");
    assert_eq!(json["sampling"], "lanczos");
    let lut = serde_json::to_value(FilterKind::neutral(FilterType::Lut)).unwrap();
    assert_eq!(lut["passthroughAlpha"], false);
}

#[test]
fn the_menu_hides_hdr_and_missing_nvidia_filters() {
    assert!(!FilterType::HdrTonemap.available(false) && !FilterType::SdrOnHdr.available(false));
    assert!(FilterType::HdrTonemap.available(true) && FilterType::SdrOnHdr.available(true));
    assert!(FilterType::Scale.available(false));
    let without = FilterType::offered(false, false);
    assert!(!without.contains(&FilterType::HdrTonemap));
    assert!(!without.contains(&FilterType::BackgroundRemoval));
    assert!(without.contains(&FilterType::AsyncDelay));
    let with = FilterType::offered(true, false);
    for kind in [
        FilterType::BackgroundRemoval,
        FilterType::Blur,
        FilterType::BackgroundBlur,
    ] {
        assert!(kind.needs_nvidia_video() && with.contains(&kind));
    }
    assert!(!with.contains(&FilterType::SdrOnHdr));
    let wide = FilterType::offered(false, true);
    assert!(wide.contains(&FilterType::HdrTonemap) && wide.contains(&FilterType::SdrOnHdr));
}

#[test]
fn async_delays_add_up_over_enabled_filters() {
    let mut c = SceneCollection::new("A");
    let cam = c
        .add_source(
            c.program,
            "cam",
            SourceKind::Color {
                rgba: 0,
                width: 1920,
                height: 1080,
            },
        )
        .unwrap();
    for ms in [300, 200, 50] {
        c.add_filter(cam, FilterType::AsyncDelay).unwrap();
        let mut filter = c.sources[0].filters.last().unwrap().clone();
        filter.kind = FilterKind::AsyncDelay { ms };
        filter.enabled = ms != 50;
        c.update_filter(cam, filter).unwrap();
    }
    c.add_filter(cam, FilterType::Sharpen).unwrap();
    assert_eq!(c.sources[0].async_delay_ms(), 500);
}

#[test]
fn radio_voice_preset_replaces_the_audio_chain_and_repeats_safely() {
    let mut c = SceneCollection::new("A");
    let mic = c
        .add_source(
            c.program,
            "mic",
            SourceKind::AudioInput {
                device_id: String::new(),
                downmix: true,
                channel_map: Vec::new(),
            },
        )
        .unwrap();
    c.add_filter(mic, FilterType::Gain).unwrap();
    let video = c.add_filter(mic, FilterType::Sharpen).unwrap();
    let apply = SceneCommand::ApplyPreset {
        source: mic,
        preset: FilterPreset::RadioVoice,
    };
    c.apply(apply.clone()).unwrap();
    c.apply(apply).unwrap();
    let all = &c.source(mic).unwrap().filters;
    assert_eq!(all[0].id, video);
    let filters = &all[1..];
    assert_eq!(filters.len(), FilterPreset::RadioVoice.filters().len());
    assert!(filters.iter().all(|f| f.enabled && f.kind.is_audio()));
    assert!(matches!(
        filters.last().unwrap().kind,
        FilterKind::Limiter { .. }
    ));
}

#[test]
fn monitor_starts_on_the_default_device_at_full_volume() {
    assert_eq!(
        FilterKind::neutral(FilterType::Monitor),
        FilterKind::Monitor {
            device: String::new(),
            volume: FilterKind::MONITOR_MAX_VOLUME,
        }
    );
    let json = serde_json::to_value(FilterKind::neutral(FilterType::Monitor)).unwrap();
    assert_eq!(json["type"], "monitor");
    assert_eq!(json["volume"], 100.0);
    assert!(FilterType::offered(false, false).contains(&FilterType::Monitor));
}
