use rollive_desktop::logs::{LogHandle, level_filter};
use rollive_setup::LogLevel;
use tracing_subscriber::filter::LevelFilter;

#[test]
fn writes_daily_files_and_changes_level_live() {
    let dir = tempfile::tempdir().unwrap();
    let logs = LogHandle::init(dir.path(), LogLevel::Warn).unwrap();
    tracing::debug!("hidden");
    logs.set_level(LogLevel::Debug);
    tracing::debug!("visible debug line");
    assert_eq!(logs.dir(), dir.path());
    assert!(format!("{logs:?}").contains("LogHandle"));
    assert!(LogHandle::init(dir.path(), LogLevel::Info).is_err());
    drop(logs);
    let text: String = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|e| std::fs::read_to_string(e.unwrap().path()).unwrap())
        .collect();
    assert!(text.contains("visible debug line"));
    assert!(!text.contains("hidden"));
}

#[test]
fn every_level_maps_to_a_filter() {
    assert_eq!(level_filter(LogLevel::Error), LevelFilter::ERROR);
    assert_eq!(level_filter(LogLevel::Warn), LevelFilter::WARN);
    assert_eq!(level_filter(LogLevel::Info), LevelFilter::INFO);
    assert_eq!(level_filter(LogLevel::Debug), LevelFilter::DEBUG);
}
