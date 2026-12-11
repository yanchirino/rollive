use rollive_scene::{ChatOverlaySettings, FeaturedSettings, OverlayStyle, Platform, SourceKind};

#[test]
fn chat_sources_start_from_the_designed_defaults() {
    let chat = ChatOverlaySettings::default();
    assert_eq!(chat.style, OverlayStyle::Panel);
    assert_eq!(chat.platforms, Platform::with_accounts());
    assert_eq!((chat.max_lines, chat.fade_s), (50, 0));
    assert_eq!(chat.font.size, 13.0);
    let featured = FeaturedSettings::default();
    assert_eq!(featured.style, OverlayStyle::Banner);
    assert_eq!(featured.accent, 0x00ae_ffff);
    assert_eq!(featured.font.size, 18.0);
}

#[test]
fn chat_sources_keep_their_settings_in_range() {
    let chat = SourceKind::Chat(ChatOverlaySettings {
        max_lines: 0,
        fade_s: 10_000,
        width: 0,
        height: 99_999,
        ..ChatOverlaySettings::default()
    })
    .sanitized();
    let SourceKind::Chat(chat) = chat else {
        panic!("still a chat source");
    };
    assert_eq!((chat.max_lines, chat.fade_s), (1, 600));
    assert_eq!((chat.width, chat.height), (1, 4096));
    let featured = SourceKind::FeaturedMessage(FeaturedSettings {
        width: 0,
        ..FeaturedSettings::default()
    })
    .sanitized();
    let SourceKind::FeaturedMessage(featured) = featured else {
        panic!("still a featured-message source");
    };
    assert_eq!(featured.width, 1);
}

#[test]
fn chat_sources_save_and_load() {
    let chat = SourceKind::Chat(ChatOverlaySettings {
        platforms: vec![Platform::Kick],
        style: OverlayStyle::Minimal,
        ..ChatOverlaySettings::default()
    });
    let json = serde_json::to_value(&chat).unwrap();
    assert_eq!(json["type"], "chat");
    assert_eq!(json["style"], "minimal");
    assert_eq!(json["platforms"][0], "kick");
    assert_eq!(serde_json::from_value::<SourceKind>(json).unwrap(), chat);
    let featured: SourceKind = serde_json::from_str(r#"{"type":"featuredMessage"}"#).unwrap();
    assert_eq!(
        featured,
        SourceKind::FeaturedMessage(FeaturedSettings::default())
    );
    assert!(!featured.is_duplicable());
    assert!(featured.has_video());
}
