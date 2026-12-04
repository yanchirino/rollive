use std::time::{Duration, Instant};

use rollive_desktop::updates::{
    PendingUpdate, ProgressThrottle, UNCONFIGURED_PUBKEY, UpdateInfo, UpdateOverview,
    UpdateProgress, UpdateStatus, is_configured, updater_pubkey,
};
use serde_json::json;

const SHIPPED_CONFIG: &str = include_str!("../tauri.conf.json");

#[test]
fn the_shipped_config_keeps_updates_off_until_a_key_is_pasted() {
    let config: tauri::Config = serde_json::from_str(SHIPPED_CONFIG).unwrap();
    assert_eq!(updater_pubkey(&config), Some(UNCONFIGURED_PUBKEY));
    assert!(!is_configured(updater_pubkey(&config)));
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
fn progress_is_reported_at_most_every_100_ms_and_always_at_the_end() {
    let start = Instant::now();
    let mut throttle = ProgressThrottle::default();
    let total = Some(300);
    let first = throttle.chunk(100, total, start);
    assert_eq!(
        first,
        Some(UpdateProgress {
            downloaded: 100,
            total
        })
    );
    assert_eq!(
        throttle.chunk(100, total, start + Duration::from_millis(50)),
        None
    );
    let last = throttle.chunk(100, total, start + Duration::from_millis(60));
    assert_eq!(last.map(|p| p.downloaded), Some(300));
    let mut unknown = ProgressThrottle::default();
    assert!(unknown.chunk(10, None, start).is_some());
    assert!(
        unknown
            .chunk(10, None, start + Duration::from_millis(99))
            .is_none()
    );
    let later = unknown.chunk(10, None, start + Duration::from_millis(100));
    assert_eq!(later.map(|p| (p.downloaded, p.total)), Some((30, None)));
}

#[test]
fn a_pending_download_can_be_cancelled() {
    let pending = PendingUpdate::default();
    assert!(pending.get().is_none());
    pending.set(None);
    pending.cancel();
    let (sender, receiver) = std::sync::mpsc::channel::<()>();
    let download = tauri::async_runtime::spawn(async move {
        std::future::pending::<()>().await;
        let _ = sender.send(());
    });
    pending.start(download);
    pending.cancel();
    assert!(receiver.recv_timeout(Duration::from_secs(5)).is_err());
    assert!(format!("{pending:?}").starts_with("PendingUpdate"));
}
