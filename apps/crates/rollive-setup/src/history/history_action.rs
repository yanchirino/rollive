use rollive_scene::{FilterId, SceneCommand, SceneId, SceneItemId, SourceId};

use super::audio_setting::AudioSetting;
use crate::source_audio::SourceAudio;

/// What one undoable step did; repeatable steps of the same action merge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HistoryAction {
    /// Any edit that is never repeated as a gesture.
    Edit,
    Transform(SceneId, SceneItemId),
    Transforms(SceneId),
    Filter(SourceId, FilterId),
    SourceSettings(SourceId),
    Audio(SourceId, AudioSetting),
}

impl HistoryAction {
    pub fn of_command(command: &SceneCommand) -> Self {
        match command {
            SceneCommand::SetTransform { scene, item, .. } => Self::Transform(*scene, *item),
            SceneCommand::SetTransforms { scene, .. } | SceneCommand::ResizeGroup { scene, .. } => {
                Self::Transforms(*scene)
            }
            SceneCommand::UpdateFilter { source, filter } => Self::Filter(*source, filter.id),
            SceneCommand::UpdateSource { source, .. } => Self::SourceSettings(*source),
            _ => Self::Edit,
        }
    }

    /// The step that turns `before` into `after` for one source's mixer settings.
    pub fn of_audio(source: SourceId, before: &SourceAudio, after: &SourceAudio) -> Self {
        let changed = [
            (
                before.volume_db.to_bits() != after.volume_db.to_bits(),
                AudioSetting::Volume,
            ),
            (before.muted != after.muted, AudioSetting::Muted),
            (before.mono != after.mono, AudioSetting::Mono),
            (
                before.balance.to_bits() != after.balance.to_bits(),
                AudioSetting::Balance,
            ),
            (
                before.sync_offset_ms != after.sync_offset_ms,
                AudioSetting::SyncOffset,
            ),
            (
                before.monitoring != after.monitoring,
                AudioSetting::Monitoring,
            ),
            (before.tracks != after.tracks, AudioSetting::Tracks),
            (
                before.push_to_talk != after.push_to_talk,
                AudioSetting::PushToTalk,
            ),
            (
                before.push_to_mute != after.push_to_mute,
                AudioSetting::PushToMute,
            ),
        ];
        let mut settings = changed.iter().filter(|(c, _)| *c).map(|(_, s)| *s);
        let setting = match (settings.next(), settings.next()) {
            (Some(one), None) => one,
            _ => AudioSetting::Several,
        };
        Self::Audio(source, setting)
    }

    pub fn repeatable(self) -> bool {
        match self {
            Self::Edit => false,
            Self::Audio(_, setting) => setting.repeatable(),
            Self::Transform(..)
            | Self::Transforms(_)
            | Self::Filter(..)
            | Self::SourceSettings(_) => true,
        }
    }
}
