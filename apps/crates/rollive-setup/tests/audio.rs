use rollive_scene::SourceId;
use rollive_setup::{AudioSettings, SourceAudio, TRACK_COUNT};

#[test]
fn recordings_write_the_picked_tracks_and_sources_feed_all_by_default() {
    use rollive_setup::RecordingSettings;

    assert_eq!(RecordingSettings::default().track_indexes(), [0]);
    let picked = RecordingSettings {
        tracks: 0b10_0101,
        ..RecordingSettings::default()
    };
    assert_eq!(picked.track_indexes(), [0, 2, 5]);
    let none = RecordingSettings {
        tracks: 0,
        ..RecordingSettings::default()
    };
    assert_eq!(none.track_indexes(), [0]);
    let source = SourceAudio::default();
    assert!((0..TRACK_COUNT).all(|t| source.on_track(t)));
    assert_eq!(AudioSettings::default().source(SourceId::new()), source);
}

#[test]
fn old_files_without_new_audio_fields_load_with_defaults() {
    let audio: AudioSettings = serde_json::from_str(r#"{"sources":{}}"#).unwrap();
    assert_eq!(audio, AudioSettings::default());
}
