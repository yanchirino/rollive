use std::time::Duration;

use rollive_setup::{AppPrefs, FeaturedPrefs, FrontendAction};

#[test]
fn featured_messages_show_ten_seconds_by_default() {
    assert_eq!(
        AppPrefs::default().featured.duration(),
        Some(Duration::from_secs(10))
    );
    let held = FeaturedPrefs {
        until_removed: true,
        ..FeaturedPrefs::default()
    };
    assert_eq!(held.duration(), None);
    let zero = FeaturedPrefs {
        seconds: 0,
        until_removed: false,
    };
    assert_eq!(zero.duration(), Some(Duration::from_secs(1)));
}

#[test]
fn featured_prefs_load_from_older_files() {
    let prefs: AppPrefs = serde_json::from_str(r#"{"locale":"es"}"#).unwrap();
    assert_eq!(prefs.featured, FeaturedPrefs::default());
    let prefs: AppPrefs = serde_json::from_str(r#"{"featured":{"untilRemoved":true}}"#).unwrap();
    assert_eq!(prefs.featured.seconds, 10);
    assert!(prefs.featured.until_removed);
}

#[test]
fn featured_hotkeys_have_no_pair() {
    assert_eq!(FrontendAction::ClearFeatured.pair(), None);
    assert_eq!(FrontendAction::SkipFeatured.pair(), None);
}
