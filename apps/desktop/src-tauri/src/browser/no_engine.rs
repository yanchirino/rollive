use std::path::PathBuf;
use std::sync::mpsc::Sender;

use rollive_media::AudioBlock;
use rollive_render::Gpu;
use rollive_scene::{BrowserEvent, BrowserSettings, SourceId};

use super::main_thread::MainThread;
use super::page_request::PageRequest;
use crate::media::MediaFrame;

/// Stands in for the page engine in builds without the `browser` feature: pages never open, so
/// browser sources show nothing and `available` says so.
#[derive(Debug, Default)]
pub struct BrowserEngine;

impl BrowserEngine {
    pub fn available() -> bool {
        false
    }

    pub fn new(
        _main_thread: MainThread,
        _cache: PathBuf,
        _requests: Sender<(SourceId, PageRequest)>,
    ) -> Self {
        Self
    }

    pub fn start(&self) {}

    pub fn attach_gpu(&mut self, _gpu: &Gpu) {}

    pub fn open(&mut self, _source: SourceId, _settings: &BrowserSettings) {}

    pub fn close(&mut self, _source: SourceId) {}

    pub fn reload(&mut self, _source: SourceId) {}

    pub fn send(&mut self, _source: SourceId, _event: &BrowserEvent) {}

    pub fn take_frame(&mut self, _source: SourceId) -> Option<MediaFrame> {
        None
    }

    pub fn answer(&mut self, _source: SourceId, _id: u64, _value: &serde_json::Value) {}

    pub fn take_audio(&mut self, _source: SourceId) -> Option<AudioBlock> {
        None
    }
}
