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
fn release_notes_become_one_change_per_line() {
    let info = UpdateInfo::new(
        "1.5.0",
        "1.4.2",
        Some("- Transiciones\n\n* Proyectores\n• Audio\n"),
    );
    assert_eq!(info.notes, ["Transiciones", "Proyectores", "Audio"]);
    assert_eq!(
        UpdateInfo::new("1.5.0", "1.4.2", None).notes,
        Vec::<String>::new()
    );
    let status = serde_json::to_value(UpdateStatus::Available(info)).unwrap();
    assert_eq!(
        status,
        json!({"state": "available", "version": "1.5.0", "currentVersion": "1.4.2",
               "notes": ["Transiciones", "Proyectores", "Audio"]})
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
    assert!(!pending.is_ready());
    pending.store(vec![1, 2, 3]);
    pending.set(None);
    assert!(pending.is_ready());
    assert_eq!(pending.take_package(), Some(vec![1, 2, 3]));
    assert!(!pending.is_ready());
    assert!(format!("{pending:?}").starts_with("PendingUpdate"));
}
