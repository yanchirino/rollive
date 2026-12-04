use rollive_scene::{
    Activity, BrowserInput, BrowserSettings, ImageSettings, MediaColorRange, MediaCommand,
    MediaInput, MediaSettings, MediaState, PagePermission, SceneCollection, SlideMode,
    SlidePlayback, SlideTransition, SlideshowBehavior, SlideshowSettings, SourceKind, TextFont,
    TextInput, TextSettings,
};
use serde_json::json;

#[test]
fn new_sources_start_from_the_reference_defaults() {
    let media = MediaSettings::default();
    assert!(!media.looped && media.restart_on_activate && media.clear_on_media_end);
    assert!(!media.close_when_inactive && !media.hw_decode && !media.linear_alpha);
    assert_eq!(
        (media.speed_percent, media.color_range),
        (100, MediaColorRange::Auto)
    );
    let MediaInput::Network {
        buffering_mb,
        reconnect_delay_sec,
        seekable,
        ..
    } = MediaInput::network("rtmp://x")
    else {
        unreachable!();
    };
    assert_eq!(
        (buffering_mb, reconnect_delay_sec, seekable),
        (2, 10, false)
    );
    let slides = SlideshowSettings::default();
    assert_eq!(
        (
            slides.transition,
            slides.slide_time_ms,
            slides.transition_ms
        ),
        (SlideTransition::Fade, 2000, 700)
    );
    assert_eq!((slides.width, slides.height), (1920, 1080));
    assert_eq!(
        (
            slides.mode,
            slides.playback,
            slides.behavior,
            slides.hide_when_done
        ),
        (
            SlideMode::Auto,
            SlidePlayback::Loop,
            SlideshowBehavior::AlwaysPlay,
            false
        )
    );
    let browser = BrowserSettings::default();
    assert_eq!((browser.width, browser.height, browser.fps), (800, 600, 30));
    assert_ne!(browser.css, "");
    assert!(
        !browser.shutdown_when_hidden && !browser.refresh_when_active && !browser.reroute_audio
    );
    assert!(!browser.custom_fps);
    assert_eq!(browser.page_permissions, PagePermission::ReadStatus);
    let text = TextSettings::default();
    assert_eq!(text.font, TextFont::default());
    assert_ne!(text.font.face, "");
    assert_eq!(
        (text.color1, text.color2, text.log_lines),
        (0xffff_ffff, 0xffff_ffff, 6)
    );
    assert!(text.antialiasing && !text.outline && !text.drop_shadow && !text.word_wrap);
    let image = ImageSettings::default();
    assert!(!image.unload_when_hidden && !image.linear_alpha);
}

#[test]
fn missing_fields_load_as_defaults_and_enums_are_camel_case() {
    let media: SourceKind = serde_json::from_value(json!({
        "type": "media",
        "input": {"type": "network", "url": "srt://x"}
    }))
    .unwrap();
    let SourceKind::Media(media) = media else {
        unreachable!();
    };
    assert_eq!(media.input, MediaInput::network("srt://x"));
    assert!(media.restart_on_activate);
    let slides = serde_json::to_value(SourceKind::Slideshow(SlideshowSettings {
        transition: SlideTransition::Swipe,
        playback: SlidePlayback::Random,
        behavior: SlideshowBehavior::PauseUnpause,
        mode: SlideMode::Manual,
        ..SlideshowSettings::default()
    }))
    .unwrap();
    assert_eq!(slides["type"], "slideshow");
    assert_eq!(slides["transition"], "swipe");
    assert_eq!(slides["playback"], "random");
    assert_eq!(slides["behavior"], "pauseUnpause");
    assert_eq!(slides["mode"], "manual");
    assert_eq!(slides["slideTimeMs"], 2000);
    let browser = serde_json::to_value(BrowserInput::LocalFile { path: "/a".into() }).unwrap();
    assert_eq!(browser, json!({"type": "localFile", "path": "/a"}));
    let text = serde_json::to_value(TextInput::File { path: "/t".into() }).unwrap();
    assert_eq!(text, json!({"type": "file", "path": "/t"}));
    assert_eq!(
        serde_json::to_value(MediaColorRange::Partial).unwrap(),
        json!("partial")
    );
    assert_eq!(
        serde_json::to_value(MediaCommand::Seek { ms: 90_000 }).unwrap(),
        json!({"type": "seek", "ms": 90_000})
    );
    assert_eq!(
        serde_json::to_value(MediaState::Ended).unwrap(),
        json!("ended")
    );
    assert_eq!(MediaState::default(), MediaState::Stopped);
}

#[test]
fn media_settings_are_kept_inside_their_ranges() {
    let SourceKind::Media(media) = SourceKind::Media(MediaSettings {
        speed_percent: 500,
        input: MediaInput::Network {
            url: "u".into(),
            format: String::new(),
            buffering_mb: 99,
            reconnect_delay_sec: 0,
            seekable: false,
            ffmpeg_options: String::new(),
        },
        ..MediaSettings::default()
    })
    .sanitized() else {
        unreachable!();
    };
    assert_eq!(media.speed_percent, 100);
    let MediaInput::Network {
        buffering_mb,
        reconnect_delay_sec,
        ..
    } = media.input
    else {
        unreachable!();
    };
    assert_eq!((buffering_mb, reconnect_delay_sec), (16, 10));
    let SourceKind::Media(slow) = SourceKind::Media(MediaSettings {
        input: MediaInput::Network {
            url: "u".into(),
            format: String::new(),
            buffering_mb: 1,
            reconnect_delay_sec: 600,
            seekable: false,
            ffmpeg_options: String::new(),
        },
        ..MediaSettings::default()
    })
    .sanitized() else {
        unreachable!();
    };
    assert!(matches!(
        slow.input,
        MediaInput::Network {
            reconnect_delay_sec: 60,
            ..
        }
    ));
}

#[test]
fn slideshow_browser_text_and_colour_settings_are_kept_inside_their_ranges() {
    let SourceKind::Slideshow(slides) = SourceKind::Slideshow(SlideshowSettings {
        slide_time_ms: 1,
        transition_ms: 9_999_999,
        width: 0,
        height: 99_999,
        ..SlideshowSettings::default()
    })
    .sanitized() else {
        unreachable!();
    };
    assert_eq!(
        (
            slides.slide_time_ms,
            slides.transition_ms,
            slides.width,
            slides.height
        ),
        (50, 3_600_000, 1, 8192)
    );
    let SourceKind::Browser(browser) = SourceKind::Browser(BrowserSettings {
        width: 0,
        height: 10_000,
        fps: 120,
        ..BrowserSettings::default()
    })
    .sanitized() else {
        unreachable!();
    };
    assert_eq!((browser.width, browser.height, browser.fps), (1, 8192, 60));
    let SourceKind::Text(text) = SourceKind::Text(TextSettings {
        custom_width: 5000,
        log_lines: 0,
        ..TextSettings::default()
    })
    .sanitized() else {
        unreachable!();
    };
    assert_eq!((text.custom_width, text.log_lines), (4096, 1));
    assert_eq!(text.wrap_width(), Some(4096));
    assert_eq!(TextSettings::default().wrap_width(), None);
    let color = SourceKind::Color {
        rgba: 1,
        width: 0,
        height: 9999,
    }
    .sanitized();
    assert_eq!(
        color,
        SourceKind::Color {
            rgba: 1,
            width: 1,
            height: 4096
        }
    );
    let mut c = SceneCollection::new("A");
    let id = c
        .add_source(c.program, "t", SourceKind::Text(TextSettings::default()))
        .unwrap();
    let wide = SourceKind::Text(TextSettings {
        custom_width: 9000,
        ..TextSettings::default()
    });
    c.update_source(id, wide).unwrap();
    let SourceKind::Text(stored) = &c.source(id).unwrap().kind else {
        unreachable!();
    };
    assert_eq!(stored.custom_width, 4096);
}

#[test]
fn speed_and_looping_only_apply_to_local_files() {
    let local = MediaSettings {
        speed_percent: 50,
        looped: true,
        ..MediaSettings::local("/a.mp4")
    };
    assert_eq!(local.effective_speed_percent(), 50);
    assert!(local.effective_looped());
    let network = MediaSettings {
        input: MediaInput::network("rtmp://x"),
        ..local.clone()
    };
    assert_eq!(network.effective_speed_percent(), 100);
    assert!(!network.effective_looped());
    let out_of_range = MediaSettings {
        speed_percent: 0,
        ..local
    };
    assert_eq!(out_of_range.effective_speed_percent(), 100);
    assert_eq!(MediaInput::default(), MediaInput::local(""));
    assert_eq!(
        BrowserInput::default(),
        BrowserInput::Url { url: String::new() }
    );
}

#[test]
fn activity_follows_visible_items_on_air_nested_scenes_and_the_preview() {
    let mut c = SceneCollection::new("A");
    let program = c.program;
    let on_air = c.add_source(program, "a", SourceKind::color()).unwrap();
    let hidden = c.add_source(program, "h", SourceKind::color()).unwrap();
    let hidden_item = c.scene(program).unwrap().items[1].id;
    c.edit_item(program, hidden_item, |item| item.visible = false)
        .unwrap();
    let inner = c.add_scene("B");
    let nested = c.add_source(inner, "n", SourceKind::color()).unwrap();
    c.add_source(program, "scene", SourceKind::Scene { scene: inner })
        .unwrap();
    c.add_source(inner, "loop", SourceKind::Scene { scene: program })
        .ok();
    let preview = c.add_scene("C");
    let previewed = c.add_source(preview, "p", SourceKind::color()).unwrap();
    c.set_preview(Some(preview)).unwrap();
    let activity = Activity::of(&c);
    assert!(activity.is_active(on_air) && activity.is_active(nested));
    assert!(!activity.is_active(hidden) && !activity.is_showing(hidden));
    assert!(!activity.is_active(previewed) && activity.is_showing(previewed));
    assert!(activity.is_showing(on_air));
}

#[test]
fn pages_paint_at_the_canvas_rate_unless_they_set_their_own() {
    let canvas = BrowserSettings::default();
    assert_eq!(canvas.render_fps(29.97), 30);
    assert_eq!(canvas.render_fps(120.0), 60);
    assert_eq!(canvas.render_fps(0.0), 1);
    let custom = BrowserSettings {
        custom_fps: true,
        fps: 15,
        ..BrowserSettings::default()
    };
    assert_eq!(custom.render_fps(60.0), 15);
}

#[test]
fn page_permissions_are_ordered_levels_that_old_setups_default() {
    let levels = [
        PagePermission::None,
        PagePermission::ReadStatus,
        PagePermission::ReadUser,
        PagePermission::Basic,
        PagePermission::Advanced,
        PagePermission::Full,
    ];
    for (index, level) in levels.iter().enumerate() {
        assert_eq!(usize::from(level.level()), index);
    }
    assert!(levels.windows(2).all(|pair| pair[0] < pair[1]));
    assert_eq!(
        serde_json::to_value(PagePermission::ReadUser).unwrap(),
        json!("readUser")
    );
    let old: BrowserSettings = serde_json::from_value(json!({"fps": 24})).unwrap();
    assert!(!old.custom_fps);
    assert_eq!(old.page_permissions, PagePermission::ReadStatus);
}
