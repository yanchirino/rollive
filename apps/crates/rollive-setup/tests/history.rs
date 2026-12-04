use std::sync::Arc;
use std::time::{Duration, Instant};

use rollive_scene::{
    Filter, FilterId, FilterKind, FilterType, SceneCommand, SceneItemId, SourceId, Transform,
};
use rollive_setup::{
    AudioSetting, History, HistoryAction, MERGE_WINDOW, Monitoring, PushKey, Setup, SetupKind,
    SetupSnapshot, SourceAudio,
};

type Edit = fn(&mut SourceAudio);

#[test]
fn audio_steps_name_the_one_setting_they_changed() {
    let source = SourceId::new();
    let base = SourceAudio::default();
    let changed = |edit: fn(&mut SourceAudio)| {
        let mut after = base;
        edit(&mut after);
        HistoryAction::of_audio(source, &base, &after)
    };
    let cases: [(Edit, AudioSetting, bool); 10] = [
        (|a| a.volume_db = -6.0, AudioSetting::Volume, true),
        (|a| a.muted = true, AudioSetting::Muted, false),
        (|a| a.mono = true, AudioSetting::Mono, false),
        (|a| a.balance = 0.5, AudioSetting::Balance, true),
        (|a| a.sync_offset_ms = 40, AudioSetting::SyncOffset, true),
        (
            |a| a.monitoring = Monitoring::MonitorOnly,
            AudioSetting::Monitoring,
            false,
        ),
        (|a| a.tracks = 1, AudioSetting::Tracks, false),
        (
            |a| {
                a.push_to_talk = PushKey {
                    enabled: true,
                    delay_ms: 200,
                };
            },
            AudioSetting::PushToTalk,
            true,
        ),
        (
            |a| a.push_to_mute.delay_ms = 100,
            AudioSetting::PushToMute,
            true,
        ),
        (
            |a| {
                a.muted = true;
                a.mono = true;
            },
            AudioSetting::Several,
            false,
        ),
    ];
    for (edit, setting, repeatable) in cases {
        let action = changed(edit);
        assert_eq!(action, HistoryAction::Audio(source, setting));
        assert_eq!(action.repeatable(), repeatable, "{setting:?}");
    }
}

#[test]
fn gestures_on_transforms_filters_and_settings_repeat() {
    let mut setup = Setup::new("A", SetupKind::Stream, "Uno");
    let scene = setup.scenes.program;
    let item = SceneItemId::new();
    let source = SourceId::new();
    let transform = SceneCommand::SetTransform {
        scene,
        item,
        transform: Transform::native(),
    };
    assert_eq!(
        HistoryAction::of_command(&transform),
        HistoryAction::Transform(scene, item)
    );
    let filter = Filter {
        id: FilterId::new(),
        enabled: true,
        kind: FilterKind::neutral(FilterType::Gain),
    };
    let id = filter.id;
    let update = SceneCommand::UpdateFilter { source, filter };
    assert_eq!(
        HistoryAction::of_command(&update),
        HistoryAction::Filter(source, id)
    );
    assert!(HistoryAction::of_command(&update).repeatable());
    let resize = SceneCommand::ResizeGroup {
        scene,
        sizes: Vec::new(),
    };
    assert_eq!(
        HistoryAction::of_command(&resize),
        HistoryAction::Transforms(scene)
    );
    let rename = SceneCommand::RenameScene {
        scene,
        name: "B".into(),
    };
    assert_eq!(HistoryAction::of_command(&rename), HistoryAction::Edit);
    assert!(!HistoryAction::Edit.repeatable());
    assert!(HistoryAction::SourceSettings(source).repeatable());
    let first = SetupSnapshot::capture(&setup, None);
    let same = SetupSnapshot::capture(&setup, Some(&first));
    assert!(Arc::ptr_eq(&first.scenes, &same.scenes));
    assert!(Arc::ptr_eq(&first.audio, &same.audio));
    setup.audio.sources.insert(source, SourceAudio::default());
    let louder = SetupSnapshot::capture(&setup, Some(&same));
    assert!(Arc::ptr_eq(&same.scenes, &louder.scenes));
    assert!(!Arc::ptr_eq(&same.audio, &louder.audio));
    first.restore(&mut setup);
    assert!(setup.audio.sources.is_empty());
}

struct Snapshots {
    setup: Setup,
    source: SourceId,
}

impl Snapshots {
    fn new() -> Self {
        Self {
            setup: Setup::new("A", SetupKind::Stream, "Uno"),
            source: SourceId::new(),
        }
    }

    fn at(&mut self, volume: i8) -> SetupSnapshot {
        let audio = SourceAudio {
            volume_db: f32::from(volume),
            ..SourceAudio::default()
        };
        self.setup.audio.sources.insert(self.source, audio);
        SetupSnapshot::capture(&self.setup, None)
    }
}

#[test]
fn undo_redo_roundtrip() {
    let mut s = Snapshots::new();
    let mut history = History::new(10);
    let now = Instant::now();
    assert!(!history.can_undo());
    history.record_step(s.at(1), None, now);
    assert!(history.can_undo());
    assert_eq!(history.last(), Some(&s.at(1)));
    assert_eq!(history.undo(s.at(2)), Some(s.at(1)));
    assert!(history.can_redo());
    assert_eq!(history.redo(s.at(1)), Some(s.at(2)));
    assert_eq!(history.redo(s.at(2)), None);
}

#[test]
fn new_change_clears_redo_and_limit_drops_oldest() {
    let mut s = Snapshots::new();
    let mut history = History::new(2);
    let now = Instant::now();
    for volume in 1..=3 {
        history.record_step(s.at(volume), None, now);
    }
    assert_eq!(history.undo(s.at(4)), Some(s.at(3)));
    history.record_step(s.at(5), None, now);
    assert!(!history.can_redo());
    assert_eq!(history.undo(s.at(6)), Some(s.at(5)));
    assert_eq!(history.undo(s.at(5)), Some(s.at(2)));
    assert_eq!(history.undo(s.at(2)), None);
    assert!(!history.can_undo());
}

#[test]
fn repeated_steps_merge_within_the_window_only() {
    let mut s = Snapshots::new();
    let volume = Some(HistoryAction::Audio(s.source, AudioSetting::Volume));
    let balance = Some(HistoryAction::Audio(s.source, AudioSetting::Balance));
    let start = Instant::now();
    let mut history = History::new(10);
    history.record_step(s.at(0), volume, start);
    history.record_step(s.at(1), volume, start + Duration::from_secs(1));
    history.record_step(s.at(2), volume, start + Duration::from_secs(2));
    history.record_step(s.at(3), balance, start + Duration::from_secs(2));
    let late = start + Duration::from_secs(2) + MERGE_WINDOW;
    history.record_step(s.at(4), balance, late);
    history.record_step(s.at(5), None, start);
    history.record_step(s.at(6), None, start);
    assert_eq!(history.undo(s.at(7)), Some(s.at(6)));
    history.record_step(s.at(8), volume, start);
    history.record_step(s.at(9), volume, start);
    assert_eq!(history.redo(s.at(10)), None);
    assert_eq!(history.undo(s.at(10)), Some(s.at(8)));
    for expected in [5, 4, 3, 0] {
        let current = s.at(99);
        assert_eq!(history.undo(current), Some(s.at(expected)));
    }
    assert!(!history.can_undo());
}
