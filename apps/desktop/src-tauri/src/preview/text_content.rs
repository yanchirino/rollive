use std::path::PathBuf;

use rollive_content::TextRenderer;
use rollive_media::Frame;
use rollive_scene::{TextInput, TextSettings};

use super::text_file_watcher::{TEXT_FILE_INTERVAL, TextFileWatcher};

/// One text source: typed text renders once per change; text from a file renders again each
/// time its watcher reads something new.
#[derive(Debug)]
pub struct TextContent {
    settings: TextSettings,
    watcher: Option<TextFileWatcher>,
    rendered: Option<u64>,
}

impl TextContent {
    pub fn new(settings: TextSettings) -> Self {
        let watcher = match &settings.input {
            TextInput::File { path } => Some(TextFileWatcher::spawn(
                PathBuf::from(path),
                settings.log_mode.then_some(settings.log_lines),
                TEXT_FILE_INTERVAL,
            )),
            TextInput::Manual { .. } => None,
        };
        Self {
            settings,
            watcher,
            rendered: None,
        }
    }

    pub fn settings(&self) -> &TextSettings {
        &self.settings
    }

    /// The new picture when the text changed; `None` while unchanged or not read yet.
    pub fn update(&mut self, renderer: &mut TextRenderer) -> Option<Option<Frame>> {
        let (version, text) = match (&self.settings.input, &self.watcher) {
            (TextInput::Manual { text }, _) => (0, Some(text.clone())),
            (TextInput::File { .. }, Some(watcher)) => watcher.latest(),
            (TextInput::File { .. }, None) => return None,
        };
        if self.watcher.is_some() && version == 0 || self.rendered == Some(version) {
            return None;
        }
        self.rendered = Some(version);
        Some(text.and_then(|text| renderer.render(&text, &self.settings).ok()))
    }
}
