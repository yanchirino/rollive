mod support;

use rollive_setup::{
    BroadcastInfo, Destination, Platform, PlatformCategory, Privacy, Setup, adopt_destinations,
};
use serde_json::json;
use support::import_old;
use uuid::Uuid;

fn old_setup(destinations: serde_json::Value) -> Setup {
    import_old(10, |value| value["destinations"] = destinations)
}

const TWITCH: &str = "00000000-0000-0000-0000-000000000001";
const CUSTOM: &str = "00000000-0000-0000-0000-000000000002";

#[test]
fn old_setups_keep_the_destinations_they_streamed_to() {
    let setup = old_setup(json!([
        {"id": TWITCH, "platform": "twitch", "name": "Twitch", "enabled": true},
        {"id": CUSTOM, "platform": "custom", "name": "Casa", "server": "rtmp://casa/app",
         "enabled": false}
    ]));
    assert_eq!(setup.destinations, [Uuid::parse_str(TWITCH).unwrap()]);
    assert_eq!(setup.imported_destinations.len(), 2);
}

#[test]
fn adopting_merges_one_account_per_platform_and_keeps_custom_ones() {
    let mut setup = old_setup(json!([
        {"id": TWITCH, "platform": "twitch", "name": "Twitch", "enabled": true},
        {"id": CUSTOM, "platform": "custom", "name": "Casa", "server": "rtmp://casa/app",
         "enabled": true}
    ]));
    let existing = Destination::new(Platform::Twitch, "Twitch", "");
    let mut all = vec![existing.clone()];
    assert!(adopt_destinations(&mut all, &mut setup));
    assert_eq!(all.len(), 2);
    assert_eq!(all[1].server, "rtmp://casa/app");
    assert_eq!(
        setup.destinations,
        [existing.id, Uuid::parse_str(CUSTOM).unwrap()]
    );
    assert_eq!(setup.imported_destinations, []);
    assert!(!adopt_destinations(&mut all, &mut setup));
}

#[test]
fn broadcast_info_finds_the_category_of_a_platform() {
    let info = BroadcastInfo {
        title: "Ep. 1".into(),
        categories: vec![PlatformCategory {
            platform: Platform::Twitch,
            id: "509658".into(),
            name: "Just Chatting".into(),
        }],
        ..BroadcastInfo::default()
    };
    assert_eq!(info.privacy, Privacy::Private);
    assert_eq!(
        info.category(Platform::Twitch).map(|c| c.id.as_str()),
        Some("509658")
    );
    assert!(info.category(Platform::Kick).is_none());
}
