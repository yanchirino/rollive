use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use rollive_media::AudioBlock;
use rollive_media::units::AUDIO_RATE;
use rollive_scene::{
    Activity, MediaCommand, MediaState, MediaStatus, SceneCollection, SourceId, SourceKind,
};
use rollive_setup::SourceHotkey;

use super::media_frame::MediaFrame;
use super::media_player::MediaPlayer;
use crate::encoding::CHANNELS;
use crate::shared::lock;
use crate::slideshow::SlideshowPlayer;

#[derive(Debug, Default)]
struct Players {
    media: HashMap<SourceId, MediaPlayer>,
    slideshows: HashMap<SourceId, SlideshowPlayer>,
    activity: Activity,
}

/// Every media source and slideshow of the setup, shared by the preview, the mixer and the
/// playback controls so each source plays on one clock.
#[derive(Debug, Clone, Default)]
pub struct MediaHub {
    players: Arc<Mutex<Players>>,
}

impl MediaHub {
    /// Follows the sources: opens new ones, applies changed settings, activates what went on air
    /// and deactivates what left it.
    pub fn sync(&self, scenes: &SceneCollection, now: Instant) {
        let mut players = lock(&self.players);
        let activity = Activity::of(scenes);
        let players = &mut *players;
        players.media.retain(|id, _| {
            scenes
                .source(*id)
                .is_ok_and(|s| matches!(s.kind, SourceKind::Media(_)))
        });
        players.slideshows.retain(|id, player| {
            scenes.source(*id).is_ok_and(
                |s| matches!(&s.kind, SourceKind::Slideshow(ss) if ss == player.settings()),
            )
        });
        for source in scenes.all_sources() {
            let active = activity.is_active(source.id);
            match &source.kind {
                SourceKind::Media(settings) => {
                    let player = players.media.entry(source.id);
                    let player = match player {
                        std::collections::hash_map::Entry::Occupied(entry) => {
                            let player = entry.into_mut();
                            if player.reopens_for(settings) {
                                *player = MediaPlayer::new(settings.clone(), active, now);
                            } else if player.settings() != settings {
                                player.adjust(settings.clone(), now);
                            }
                            player
                        }
                        std::collections::hash_map::Entry::Vacant(entry) => {
                            entry.insert(MediaPlayer::new(settings.clone(), active, now))
                        }
                    };
                    player.set_active(active, now);
                    player.tick(now);
                }
                SourceKind::Slideshow(settings) => {
                    let player = players
                        .slideshows
                        .entry(source.id)
                        .or_insert_with(|| SlideshowPlayer::new(settings.clone(), active, now));
                    player.set_active(active);
                    player.tick(now);
                }
                _ => {}
            }
        }
        players.activity = activity;
    }

    /// Picture changes due at `now`; media pictures trail by their source's async delay.
    pub fn frames(&self, scenes: &SceneCollection, now: Instant) -> Vec<(SourceId, MediaFrame)> {
        let mut players = lock(&self.players);
        let mut frames = Vec::new();
        for (id, player) in &mut players.media {
            let delay = scenes
                .source(*id)
                .map_or(0, rollive_scene::Source::async_delay_ms);
            let at = now
                .checked_sub(Duration::from_millis(u64::from(delay)))
                .unwrap_or(now);
            if let Some(frame) = player.video(at) {
                frames.push((*id, frame));
            }
        }
        for (id, player) in &mut players.slideshows {
            if let Some(frame) = player.video(now) {
                frames.push((*id, frame));
            }
        }
        frames
    }

    /// Sound each media source among `heard` played since the last call; the others still
    /// consume theirs so they stay in step.
    pub fn audio(&self, heard: &[SourceId], now: Instant) -> Vec<(SourceId, AudioBlock)> {
        lock(&self.players)
            .media
            .iter_mut()
            .map(|(id, player)| (*id, player.audio(now)))
            .filter(|(id, _)| heard.contains(id))
            .map(|(id, samples)| {
                (
                    id,
                    AudioBlock {
                        samples,
                        channels: CHANNELS,
                        sample_rate: AUDIO_RATE,
                    },
                )
            })
            .collect()
    }

    /// Applies `command` to `source`; `false` when it is neither media nor a slideshow.
    pub fn command(&self, source: SourceId, command: MediaCommand, now: Instant) -> bool {
        let mut players = lock(&self.players);
        if let Some(player) = players.media.get_mut(&source) {
            player.command(command, now);
            return true;
        }
        if let Some(player) = players.slideshows.get_mut(&source) {
            player.command(command, now);
            return true;
        }
        false
    }

    /// A per-source shortcut: it only acts on a showing source, play and pause only change
    /// what they would change, and slide steps only work in manual mode.
    pub fn hotkey(&self, source: SourceId, action: SourceHotkey, now: Instant) {
        let command = {
            let players = lock(&self.players);
            if !players.activity.is_showing(source) {
                return;
            }
            let state = players
                .media
                .get(&source)
                .map(|p| p.status(source, now).state)
                .or_else(|| players.slideshows.get(&source).map(|p| p.state().state()));
            let manual = players
                .slideshows
                .get(&source)
                .is_some_and(|p| p.state().is_manual());
            match action {
                SourceHotkey::MediaPlay if state != Some(MediaState::Playing) => MediaCommand::Play,
                SourceHotkey::MediaPause if state == Some(MediaState::Playing) => {
                    MediaCommand::Pause
                }
                SourceHotkey::MediaPlayPause => MediaCommand::PlayPause,
                SourceHotkey::MediaRestart => MediaCommand::Restart,
                SourceHotkey::MediaStop => MediaCommand::Stop,
                SourceHotkey::SlideNext if manual => MediaCommand::Next,
                SourceHotkey::SlidePrevious if manual => MediaCommand::Previous,
                _ => return,
            }
        };
        self.command(source, command, now);
    }

    pub fn statuses(&self, now: Instant) -> Vec<MediaStatus> {
        let players = lock(&self.players);
        players
            .media
            .iter()
            .map(|(id, player)| player.status(*id, now))
            .chain(
                players
                    .slideshows
                    .iter()
                    .map(|(id, player)| player.status(*id)),
            )
            .collect()
    }
}
