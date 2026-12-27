use rollive_desktop::updates::{
    PendingUpdate, UNCONFIGURED_PUBKEY, UpdateInfo, UpdateOverview, UpdateStatus, is_configured,
    updater_pubkey,
};
use serde_json::json;

const SHIPPED_CONFIG: &str = include_str!("../tauri.conf.json");

#[test]
fn the_shipped_config_checks_the_stable_channel_with_its_key() {
    let config: tauri::Config = serde_json::from_str(SHIPPED_CONFIG).unwrap();
    assert!(is_configured(updater_pubkey(&config)));
    let endpoints = &config.plugins.0["updater"]["endpoints"];
    assert!(
        endpoints[0]
            .as_str()
            .unwrap()
            .ends_with("/releases/latest/download/latest.json")
    );
}

#[test]
fn only_a_real_key_turns_updates_on() {
    assert!(!is_configured(None));
    assert!(!is_configured(Some("")));
    assert!(!is_configured(Some("  ")));
    assert!(!is_configured(Some(UNCONFIGURED_PUBKEY)));
    assert!(is_configured(Some(
        "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk="
    )));
}

#[test]
fn an_available_update_carries_its_notes_and_date() {
    let info = UpdateInfo {
        version: "1.5.0".into(),
        current_version: "1.4.2".into(),
        notes: "- Transiciones\n- **Audio**".into(),
        published_at: Some(1_798_332_394_000),
    };
    let status = serde_json::to_value(UpdateStatus::Available(info)).unwrap();
    assert_eq!(
        status,
        json!({"state": "available", "version": "1.5.0", "currentVersion": "1.4.2",
               "notes": "- Transiciones\n- **Audio**", "publishedAt": 1_798_332_394_000_i64})
    );
    for (status, state) in [
        (UpdateStatus::Disabled, "disabled"),
        (UpdateStatus::UpToDate, "upToDate"),
        (UpdateStatus::Failed, "failed"),
    ] {
        assert_eq!(
            serde_json::to_value(status).unwrap(),
            json!({ "state": state })
        );
    }
    let overview = UpdateOverview {
        current_version: "0.1.0".into(),
        configured: false,
    };
    assert_eq!(
        serde_json::to_value(overview).unwrap(),
        json!({"currentVersion": "0.1.0", "configured": false})
    );
}

#[test]
fn a_downloaded_package_waits_until_installed() {
    let pending = PendingUpdate::default();
    assert!(pending.get().is_none());
    assert!(pending.package_size().is_none());
    pending.store(vec![1, 2, 3]);
    pending.set(None);
    assert!(pending.package_size().is_some());
    assert_eq!(pending.take_package(), Some(vec![1, 2, 3]));
    assert!(pending.package_size().is_none());
    assert!(format!("{pending:?}").starts_with("PendingUpdate"));
}
