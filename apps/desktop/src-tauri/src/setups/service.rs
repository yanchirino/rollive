use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use rollive_scene::{SceneCommand, SourceId};
use rollive_setup::{
    AppPrefs, BroadcastInfo, Destination, HistoryAction, PrefsStore, Setup, SetupKind,
    SetupSnapshot, SetupStore, SetupSummary, SourceAudio, TRACK_COUNT, adopt_destinations,
};
use uuid::Uuid;

use super::error::{Result, ServiceError};
use super::migrations::{adopt_saved_destinations, move_push_to_talk};
use super::session::Session;
use super::setup_feed::SetupFeed;
use super::setup_writer::SetupWriter;

/// Owns the setup store and the active setup; every mutation is published to the feed and
/// queued for a deferred write.
#[derive(Debug)]
pub struct SetupService {
    store: SetupStore,
    writer: SetupWriter,
    feed: SetupFeed,
    prefs_store: PrefsStore,
    pub(super) prefs: AppPrefs,
    pub(super) session: Option<Session>,
}

impl SetupService {
    pub fn open(dir: &Path) -> Result<Self> {
        let store = SetupStore::open(dir)?;
        let prefs_store = PrefsStore::new(dir);
        let mut prefs = prefs_store.load()?;
        if let Some(legacy) = prefs.legacy_push_to_talk.take() {
            move_push_to_talk(&store, legacy)?;
            prefs_store.save(&prefs)?;
        }
        if adopt_saved_destinations(&store, &mut prefs)? {
            prefs_store.save(&prefs)?;
        }
        let session = prefs
            .active_setup
            .as_deref()
            .and_then(|name| store.load(name).ok())
            .map(Session::new);
        Ok(Self {
            writer: SetupWriter::new(store.clone()),
            feed: SetupFeed::new(session.as_ref().map(|s| s.setup.clone()), prefs.clone()),
            store,
            prefs_store,
            prefs,
            session,
        })
    }

    /// Imports the bundled templates when the user has no setups yet.
    pub fn seed_templates(&self, templates: &Path) -> Result<()> {
        if !self.store.list()?.is_empty() {
            return Ok(());
        }
        for entry in std::fs::read_dir(templates).map_err(rollive_setup::SetupError::from)? {
            let path = entry.map_err(rollive_setup::SetupError::from)?.path();
            self.store.import(&path)?;
        }
        Ok(())
    }

    pub fn list(&self) -> Result<Vec<SetupSummary>> {
        self.writer.flush();
        Ok(self.store.summaries()?)
    }

    /// Lists the setups in the order of `names` from now on.
    pub fn reorder(&self, names: &[String]) -> Result<Vec<SetupSummary>> {
        self.store.reorder(names)?;
        self.list()
    }

    pub fn active(&self) -> Option<&Setup> {
        self.session.as_ref().map(|s| &s.setup)
    }

    pub fn require_active(&self) -> Result<Setup> {
        self.active().cloned().ok_or(ServiceError::NoActiveSetup)
    }

    /// The app-wide destinations the active setup streams to.
    pub fn streamed(&self) -> Vec<Destination> {
        self.active()
            .map_or_else(Vec::new, |setup| setup.streamed(&self.prefs.destinations))
    }

    pub fn prefs(&self) -> &AppPrefs {
        &self.prefs
    }

    /// What threads that must not hold the lock read the active setup and preferences from.
    pub fn feed(&self) -> SetupFeed {
        self.feed.clone()
    }

    pub fn set_prefs(&mut self, prefs: AppPrefs) -> Result<()> {
        self.prefs_store.save(&prefs)?;
        let take_changed = (prefs.studio.scene_duplication, prefs.studio.edit_properties)
            != (
                self.prefs.studio.scene_duplication,
                self.prefs.studio.edit_properties,
            );
        self.prefs = prefs;
        self.feed.publish_prefs(self.prefs.clone());
        if take_changed {
            self.refresh_snapshot()?;
            self.publish();
        }
        Ok(())
    }

    pub fn create(&mut self, name: &str, kind: SetupKind, first_scene: &str) -> Result<Setup> {
        let setup = self.store.create(name, kind, first_scene)?;
        self.activate(&setup.name)?;
        Ok(setup)
    }

    pub fn duplicate(&self, name: &str, copy_name: &str) -> Result<Setup> {
        self.writer.flush();
        Ok(self.store.duplicate(name, copy_name)?)
    }

    pub fn import(&mut self, file: &Path) -> Result<Setup> {
        let mut setup = self.store.import(file)?;
        self.adopt(&mut setup)?;
        Ok(setup)
    }

    /// Moves an older setup's own destinations into the app-wide list and saves both.
    fn adopt(&mut self, setup: &mut Setup) -> Result<()> {
        let mut prefs = self.prefs.clone();
        if adopt_destinations(&mut prefs.destinations, setup) {
            self.store.save(setup)?;
            self.set_prefs(prefs)?;
        }
        Ok(())
    }

    pub fn set_app_destinations(&mut self, destinations: Vec<Destination>) -> Result<AppPrefs> {
        let prefs = AppPrefs {
            destinations,
            ..self.prefs.clone()
        };
        self.set_prefs(prefs)?;
        Ok(self.prefs.clone())
    }

    pub fn export(&self, name: &str, file: &Path) -> Result<()> {
        self.writer.flush();
        Ok(self.store.export(name, file)?)
    }

    pub fn rename(&mut self, from: &str, to: &str) -> Result<Setup> {
        self.writer.flush();
        let renamed = self.store.rename(from, to)?;
        if self.is_active(from) {
            self.activate(to)?;
        }
        Ok(renamed)
    }

    pub fn delete(&mut self, name: &str) -> Result<()> {
        self.writer.flush();
        self.store.delete(name)?;
        if self.is_active(name) {
            self.session = None;
            self.publish();
            self.remember_active(None)?;
        }
        Ok(())
    }

    pub fn has_vertical(&self, name: &str) -> Result<bool> {
        self.writer.flush();
        Ok(self.store.load(name)?.scenes.vertical.is_some())
    }

    pub fn activate(&mut self, name: &str) -> Result<Setup> {
        self.writer.flush();
        let setup = self.store.load(name)?;
        self.session = Some(Session::new(setup.clone()));
        self.publish();
        self.remember_active(Some(name.into()))?;
        Ok(setup)
    }

    pub fn apply(&mut self, command: SceneCommand) -> Result<Setup> {
        let session = self.session.as_mut().ok_or(ServiceError::NoActiveSetup)?;
        let action = HistoryAction::of_command(&command);
        let records = command.records_history();
        let switches = matches!(command, SceneCommand::SetProgram { .. });
        let before =
            records.then(|| SetupSnapshot::capture(&session.setup, session.history.last()));
        session.setup.scenes.apply(command)?;
        if switches {
            session.setup.scenes.clear_snapshot();
        }
        if let Some(before) = before {
            session.history.record_step(
                before,
                action.repeatable().then_some(action),
                Instant::now(),
            );
            session.setup.prune();
        }
        self.persist()
    }

    /// Changes settings that undo leaves alone, such as outputs, transitions and hotkeys, and
    /// saves them.
    pub fn configure(&mut self, change: impl FnOnce(&mut Setup)) -> Result<Setup> {
        let session = self.session.as_mut().ok_or(ServiceError::NoActiveSetup)?;
        change(&mut session.setup);
        session.setup.prune();
        self.persist()
    }

    /// Like [`Self::configure`], for changes that can be refused.
    pub fn try_configure(
        &mut self,
        change: impl FnOnce(&mut Setup) -> rollive_setup::Result<()>,
    ) -> Result<Setup> {
        let session = self.session.as_mut().ok_or(ServiceError::NoActiveSetup)?;
        let mut edited = session.setup.clone();
        change(&mut edited)?;
        edited.prune();
        session.setup = edited;
        self.persist()
    }

    /// Makes an undoable change to the scenes, sources or mixer settings as one step of
    /// `action`.
    pub fn edit(
        &mut self,
        action: HistoryAction,
        change: impl FnOnce(&mut Setup),
    ) -> Result<Setup> {
        let session = self.session.as_mut().ok_or(ServiceError::NoActiveSetup)?;
        let before = SetupSnapshot::capture(&session.setup, session.history.last());
        change(&mut session.setup);
        if SetupSnapshot::capture(&session.setup, Some(&before)) != before {
            session.history.record_step(
                before,
                action.repeatable().then_some(action),
                Instant::now(),
            );
            session.setup.prune();
        }
        self.persist()
    }

    pub fn set_kind(&mut self, kind: SetupKind) -> Result<Setup> {
        self.configure(|setup| setup.kind = kind)
    }

    pub fn set_destinations(&mut self, destinations: Vec<Uuid>) -> Result<Setup> {
        self.configure(|setup| setup.destinations = destinations)
    }

    /// Which destinations stream the vertical canvas instead of the main one.
    pub fn set_vertical_destinations(&mut self, destinations: Vec<Uuid>) -> Result<Setup> {
        let setup = self.active().ok_or(ServiceError::NoActiveSetup)?;
        if setup.scenes.vertical.is_none() {
            return Err(ServiceError::NoVertical);
        }
        self.configure(|setup| setup.vertical_destinations = destinations)
    }

    pub fn set_broadcast(&mut self, broadcast: BroadcastInfo) -> Result<Setup> {
        self.configure(|setup| setup.broadcast = broadcast)
    }

    /// One source's mixer settings, undoable; a drag of one setting undoes in one step.
    pub fn set_source_audio(&mut self, source: SourceId, audio: SourceAudio) -> Result<Setup> {
        let before = self
            .active()
            .ok_or(ServiceError::NoActiveSetup)?
            .audio
            .source(source);
        let action = HistoryAction::of_audio(source, &before, &audio);
        self.edit(action, |setup| {
            setup.audio.sources.insert(source, audio);
        })
    }

    pub fn set_track_names(&mut self, names: [String; TRACK_COUNT]) -> Result<Setup> {
        self.configure(|setup| setup.audio.track_names = names)
    }

    /// Remembers studio mode for the next time the app opens.
    pub fn set_studio_mode(&mut self, enabled: bool) -> Result<()> {
        let prefs = AppPrefs {
            studio_mode: enabled,
            ..self.prefs.clone()
        };
        self.set_prefs(prefs)
    }

    pub fn can_undo(&self) -> bool {
        self.session.as_ref().is_some_and(|s| s.history.can_undo())
    }

    pub fn can_redo(&self) -> bool {
        self.session.as_ref().is_some_and(|s| s.history.can_redo())
    }

    pub fn undo(&mut self) -> Result<Setup> {
        self.step(|session, current| session.history.undo(current))
    }

    pub fn redo(&mut self) -> Result<Setup> {
        self.step(|session, current| session.history.redo(current))
    }

    /// Restores a snapshot while keeping what is on air and cued, unless the scene is gone.
    fn step(
        &mut self,
        pick: impl FnOnce(&mut Session, SetupSnapshot) -> Option<SetupSnapshot>,
    ) -> Result<Setup> {
        let session = self.session.as_mut().ok_or(ServiceError::NoActiveSetup)?;
        let current = SetupSnapshot::capture(&session.setup, session.history.last());
        let scenes = &session.setup.scenes;
        let (program, preview, black) = (scenes.program, scenes.preview, scenes.black);
        let vertical = scenes.vertical;
        if let Some(snapshot) = pick(session, current) {
            snapshot.restore(&mut session.setup);
            let scenes = &mut session.setup.scenes;
            let known: Vec<_> = scenes.scenes.iter().map(|s| s.id).collect();
            let exists = |id| known.contains(&id);
            if exists(program) {
                scenes.program = program;
                scenes.black = black;
            }
            if preview.is_none_or(exists) {
                scenes.preview = preview;
            }
            if let (Some(live), Some(restored)) = (vertical, &mut scenes.vertical) {
                restored.linked = live.linked;
                if exists(live.program) {
                    restored.program = live.program;
                }
                if live.preview.is_none_or(exists) {
                    restored.preview = live.preview;
                }
            }
            session.setup.prune();
        }
        self.persist()
    }

    pub(super) fn persist(&self) -> Result<Setup> {
        let setup = self.publish().ok_or(ServiceError::NoActiveSetup)?;
        self.writer.save(Arc::clone(&setup));
        Ok(Arc::unwrap_or_clone(setup))
    }

    /// Hands the active setup to the feed's readers and returns what they now see.
    pub(super) fn publish(&self) -> Option<Arc<Setup>> {
        let setup = self.active().cloned().map(Arc::new);
        self.feed.publish_setup(setup.clone());
        setup
    }

    /// Blocks until every pending change of the active setup is on disk.
    pub fn flush(&self) {
        self.writer.flush();
    }

    fn is_active(&self, name: &str) -> bool {
        self.active().is_some_and(|s| s.name == name)
    }

    fn remember_active(&mut self, name: Option<String>) -> Result<()> {
        let prefs = AppPrefs {
            active_setup: name,
            ..self.prefs.clone()
        };
        self.set_prefs(prefs)
    }
}
