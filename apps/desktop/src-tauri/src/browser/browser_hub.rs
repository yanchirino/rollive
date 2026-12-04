use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};

use rollive_media::AudioBlock;
use rollive_render::Gpu;
use rollive_scene::{
    Activity, BrowserEvent, BrowserSettings, SceneCollection, SourceId, SourceKind,
};

use super::BrowserEngine;
use super::browser_action::BrowserAction;
use super::browser_slot::BrowserSlot;
use super::main_thread::MainThread;
use super::page_request::PageRequest;
use crate::media::MediaFrame;
use crate::shared::lock;

#[derive(Debug)]
struct Pages {
    slots: HashMap<SourceId, BrowserSlot>,
    engine: BrowserEngine,
    cleared: Vec<SourceId>,
}

/// Every browser source's page, shared by the preview, the mixer and the page controls.
#[derive(Debug, Clone)]
pub struct BrowserHub {
    pages: Arc<Mutex<Pages>>,
    requests: Arc<Mutex<Receiver<(SourceId, PageRequest)>>>,
}

impl BrowserHub {
    /// `cache` is where pages keep cookies and storage between runs.
    pub fn new(main_thread: MainThread, cache: PathBuf) -> Self {
        let (sender, requests) = mpsc::channel();
        Self {
            pages: Arc::new(Mutex::new(Pages {
                slots: HashMap::new(),
                engine: BrowserEngine::new(main_thread, cache, sender),
                cleared: Vec::new(),
            })),
            requests: Arc::new(Mutex::new(requests)),
        }
    }

    /// Whether pages can render in this build.
    pub fn available() -> bool {
        BrowserEngine::available()
    }

    /// Starts the page engine ahead of the first page; call it from the main thread during setup.
    pub fn start(&self) {
        lock(&self.pages).engine.start();
    }

    /// Lets pages opened from now on paint straight into textures of `gpu`, the compositor's
    /// device, where the platform shares them.
    pub fn attach_gpu(&self, gpu: &Gpu) {
        lock(&self.pages).engine.attach_gpu(gpu);
    }

    /// Opens, closes and reloads pages as the sources, what is on air and the canvas frame rate
    /// change.
    pub fn sync(&self, scenes: &SceneCollection, canvas_fps: f64) {
        let activity = Activity::of(scenes);
        let mut pages = lock(&self.pages);
        let pages = &mut *pages;
        let gone: Vec<SourceId> = pages
            .slots
            .keys()
            .filter(|id| {
                !scenes
                    .source(**id)
                    .is_ok_and(|s| matches!(s.kind, SourceKind::Browser(_)))
            })
            .copied()
            .collect();
        for id in gone {
            if pages.slots.remove(&id).is_some_and(|slot| slot.is_open()) {
                pages.engine.close(id);
            }
        }
        for source in scenes.all_sources() {
            let SourceKind::Browser(settings) = &source.kind else {
                continue;
            };
            let settings = &BrowserSettings {
                fps: settings.render_fps(canvas_fps),
                ..settings.clone()
            };
            let slot = pages
                .slots
                .entry(source.id)
                .or_insert_with(|| BrowserSlot::new(settings.clone()));
            let actions = slot.sync(
                settings,
                activity.is_active(source.id),
                activity.is_showing(source.id),
            );
            for action in actions {
                match action {
                    BrowserAction::Open(settings) => pages.engine.open(source.id, &settings),
                    BrowserAction::Close => {
                        pages.engine.close(source.id);
                        pages.cleared.push(source.id);
                    }
                    BrowserAction::Reload => pages.engine.reload(source.id),
                }
            }
        }
    }

    /// Pictures the pages painted since the last call, and blanks for pages that closed.
    pub fn frames(&self) -> Vec<(SourceId, MediaFrame)> {
        let mut pages = lock(&self.pages);
        let pages = &mut *pages;
        let mut frames: Vec<(SourceId, MediaFrame)> = pages
            .cleared
            .drain(..)
            .map(|id| (id, MediaFrame::Clear))
            .collect();
        for (id, slot) in &pages.slots {
            if slot.is_open()
                && let Some(frame) = pages.engine.take_frame(*id)
            {
                frames.push((*id, frame));
            }
        }
        frames
    }

    /// Sound of the pages whose audio goes through the mixer.
    pub fn audio(&self) -> Vec<(SourceId, AudioBlock)> {
        let mut pages = lock(&self.pages);
        let pages = &mut *pages;
        pages
            .slots
            .iter()
            .filter(|(_, slot)| slot.is_open() && slot.settings().reroute_audio)
            .filter_map(|(id, _)| Some((*id, pages.engine.take_audio(*id)?)))
            .collect()
    }

    /// Bridge calls open pages made since the last call that their permission level allows;
    /// the rest are dropped unanswered.
    pub fn requests(&self) -> Vec<(SourceId, PageRequest)> {
        let received: Vec<_> = lock(&self.requests).try_iter().collect();
        self.allowed(received)
    }

    /// Like [`Self::requests`], but waits for the next call first; `None` once no page can
    /// call any more.
    pub fn next_requests(&self) -> Option<Vec<(SourceId, PageRequest)>> {
        let received: Vec<_> = {
            let requests = lock(&self.requests);
            let first = requests.recv().ok()?;
            std::iter::once(first).chain(requests.try_iter()).collect()
        };
        Some(self.allowed(received))
    }

    fn allowed(&self, received: Vec<(SourceId, PageRequest)>) -> Vec<(SourceId, PageRequest)> {
        let pages = lock(&self.pages);
        received
            .into_iter()
            .filter(|(id, request)| {
                pages.slots.get(id).is_some_and(|slot| {
                    slot.is_open() && request.call.required() <= slot.settings().page_permissions
                })
            })
            .collect()
    }

    /// Hands `value` back to the page script that made request `id`.
    pub fn answer(&self, source: SourceId, id: u64, value: &serde_json::Value) {
        let mut pages = lock(&self.pages);
        if pages.slots.get(&source).is_some_and(BrowserSlot::is_open) {
            pages.engine.answer(source, id, value);
        }
    }

    /// Reloads `source`'s page without its cache; `false` when it has no open page.
    pub fn refresh(&self, source: SourceId) -> bool {
        let mut pages = lock(&self.pages);
        if !pages.slots.get(&source).is_some_and(BrowserSlot::is_open) {
            return false;
        }
        pages.engine.reload(source);
        true
    }

    /// Hands mouse or keyboard input to `source`'s page; `false` when it has no open page.
    pub fn interact(&self, source: SourceId, event: &BrowserEvent) -> bool {
        let mut pages = lock(&self.pages);
        if !pages.slots.get(&source).is_some_and(BrowserSlot::is_open) {
            return false;
        }
        pages.engine.send(source, event);
        true
    }
}
